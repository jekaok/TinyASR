use cpal::{
    traits::{DeviceTrait, HostTrait, StreamTrait},
    FromSample, SizedSample,
};
use flate2::read::GzDecoder;
use std::{
    cell::OnceCell,
    io::Read,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};
use tinyasr::{lid, Files, Models, Transcription, Word};

pub const RATE: u32 = 16000;
pub const LIMIT_SECONDS: u32 = 60;

pub struct Recognizer {
    asr: Models,
    // Load language identification only when Auto is first used.
    lid: OnceCell<Result<lid::Model, String>>,
}

pub struct Recognition {
    pub text: String,
    pub language: Option<String>,
    pub confidence: Option<f32>,
}

fn unzip(data: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    GzDecoder::new(data)
        .take(128 * 1024 * 1024)
        .read_to_end(&mut out)
        .map_err(|e| e.to_string())?;
    Ok(out)
}

pub fn model() -> Result<Recognizer, String> {
    let asr = unzip(include_bytes!("../models/en-ru-uk.tzf.gz"))?;
    let vad = unzip(include_bytes!("../models/silero_vad.onnx.gz"))?;
    let mut m = Models::load(Files { asr: &asr, vad: &vad })
        .map_err(str::to_owned)?;
    m.set_threads(2);
    Ok(Recognizer { asr: m, lid: OnceCell::new() })
}

impl Recognizer {
    pub fn langs(&self) -> Vec<&str> {
        self.asr.langs()
    }

    fn language_model(&self) -> Result<&lid::Model, String> {
        self.lid.get_or_init(|| {
            let data = unzip(include_bytes!("../models/tinylid.bin.gz"))?;
            let vad = unzip(include_bytes!("../models/silero_vad.onnx.gz"))?;
            let mut model = lid::Model::from_bytes(&data).map_err(str::to_owned)?;
            model.set_vad(&vad).map_err(str::to_owned)?;
            model.set_threads(2);
            Ok(model)
        }).as_ref().map_err(Clone::clone)
    }
}

pub fn resample(input: &[f32], rate: u32) -> Vec<f32> {
    if rate == 0 || input.is_empty() {
        return Vec::new();
    }
    if rate == RATE {
        return input.to_vec();
    }
    let step = rate as f64 / RATE as f64;
    let count = (input.len() as f64 / step).floor() as usize;
    let cutoff = (1.0 / step).min(1.0) * 0.92;
    let radius = (8.0 / cutoff).ceil() as i64;
    if radius > 200 {
        return Vec::new();
    }
    let bands: Vec<Vec<f64>> = (0..128)
        .map(|phase| {
            let frac = phase as f64 / 128.0;
            (-radius..=radius)
                .map(|k| {
                    let x = k as f64 - frac;
                    if x.abs() > radius as f64 {
                        return 0.0;
                    }
                    let t = std::f64::consts::PI * x * cutoff;
                    let sinc = if t.abs() < 1e-12 { 1.0 } else { t.sin() / t };
                    sinc * (0.5 + 0.5 * (std::f64::consts::PI * x / radius as f64).cos())
                })
                .collect()
        })
        .collect();
    (0..count)
        .map(|i| {
            let pos = i as f64 * step;
            let center = pos as i64;
            let phase = ((pos - center as f64) * 128.0) as usize;
            let mut sound = 0.0;
            let mut total = 0.0;
            for (j, &w) in bands[phase.min(127)].iter().enumerate() {
                let ix = center + j as i64 - radius;
                if ix >= 0 && ix < input.len() as i64 {
                    sound += w * input[ix as usize] as f64;
                    total += w;
                }
            }
            if total.abs() > 1e-12 {
                (sound / total).clamp(-1.0, 1.0) as f32
            } else {
                0.0
            }
        })
        .collect()
}

pub fn words_text(words: impl IntoIterator<Item = Word>) -> String {
    let mut text = String::new();
    for word in words {
        if !text.is_empty() && !word.join {
            text.push(' ');
        }
        text.push_str(&word.text);
    }
    text.trim().to_owned()
}

pub fn recognize(m: &Recognizer, audio: &[f32], rate: u32, language: &str) -> Result<Recognition, String> {
    let pcm = resample(audio, rate);
    if pcm.len() < (RATE / 6) as usize {
        return Ok(Recognition { text: String::new(), language: None, confidence: None });
    }
    // A short tail lets the VAD see the ending of words at key release.
    let mut padded = pcm;
    padded.resize(padded.len() + (RATE / 5) as usize, 0.0);
    let (selected, confidence) = if language == "auto" {
        match m.language_model()?.detect(&padded, &["ru", "uk", "en"]) {
            Some((lang, confidence)) => (lang, Some(confidence)),
            None => return Ok(Recognition { text: String::new(), language: None, confidence: None }),
        }
    } else {
        (language.to_owned(), None)
    };
    let mut transcription = Transcription::new(&m.asr, &selected, 4)?;
    transcription.push(&padded);
    transcription.finish();
    Ok(Recognition {
        text: words_text(transcription.flatten()),
        language: Some(selected),
        confidence,
    })
}

struct Data {
    pcm: Vec<f32>,
    cap: usize,
}
pub struct Recording {
    stream: cpal::Stream,
    data: Arc<Mutex<Data>>,
    rate: u32,
    pub error: Arc<AtomicBool>,
}
impl Recording {
    pub fn new() -> Result<Self, String> {
        let device = cpal::default_host()
            .default_input_device()
            .ok_or("Микрофон не найден")?;
        let supported = device.default_input_config().map_err(|e| e.to_string())?;
        let config: cpal::StreamConfig = supported.config();
        let rate = config.sample_rate.0;
        if rate == 0 || rate > 384000 || config.channels == 0 {
            return Err("Формат микрофона не поддерживается".into());
        }
        let data = Arc::new(Mutex::new(Data {
            pcm: Vec::with_capacity(rate as usize * 4),
            cap: rate as usize * LIMIT_SECONDS as usize,
        }));
        let error = Arc::new(AtomicBool::new(false));
        let stream = match supported.sample_format() {
            cpal::SampleFormat::F32 => stream::<f32>(&device, &config, &data, &error),
            cpal::SampleFormat::F64 => stream::<f64>(&device, &config, &data, &error),
            cpal::SampleFormat::I16 => stream::<i16>(&device, &config, &data, &error),
            cpal::SampleFormat::U16 => stream::<u16>(&device, &config, &data, &error),
            cpal::SampleFormat::I32 => stream::<i32>(&device, &config, &data, &error),
            cpal::SampleFormat::U32 => stream::<u32>(&device, &config, &data, &error),
            cpal::SampleFormat::I8 => stream::<i8>(&device, &config, &data, &error),
            cpal::SampleFormat::U8 => stream::<u8>(&device, &config, &data, &error),
            _ => return Err("Формат микрофона не поддерживается".into()),
        }
        .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Self {
            stream,
            data,
            rate,
            error,
        })
    }
    pub fn finish(self) -> (Vec<f32>, u32) {
        drop(self.stream);
        (
            self.data
                .lock()
                .map(|mut b| std::mem::take(&mut b.pcm))
                .unwrap_or_default(),
            self.rate,
        )
    }
    pub fn failed(&self) -> bool {
        self.error.load(Ordering::Relaxed)
    }
}
fn stream<T: SizedSample>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    data: &Arc<Mutex<Data>>,
    error: &Arc<AtomicBool>,
) -> Result<cpal::Stream, cpal::BuildStreamError>
where
    f32: FromSample<T>,
{
    let channels = config.channels as usize;
    let data = Arc::clone(data);
    let error = Arc::clone(error);
    device.build_input_stream(
        config,
        move |samples: &[T], _| {
            if let Ok(mut b) = data.lock() {
                for frame in samples.chunks_exact(channels) {
                    if b.pcm.len() >= b.cap {
                        break;
                    }
                    let v = frame
                        .iter()
                        .map(|sample| sample.to_sample::<f32>())
                        .sum::<f32>()
                        / channels as f32;
                    b.pcm.push(if v.is_finite() {
                        v.clamp(-1.0, 1.0)
                    } else {
                        0.0
                    });
                }
            }
        },
        move |_| {
            error.store(true, Ordering::Relaxed);
        },
        None,
    )
}

pub fn wav(path: &std::path::Path) -> Result<(Vec<f32>, u32), String> {
    let mut r = hound::WavReader::open(path).map_err(|e| e.to_string())?;
    let s = r.spec();
    if s.channels == 0 || s.sample_rate == 0 || s.bits_per_sample == 0 {
        return Err("Bad WAV format".into());
    }
    let max = s.sample_rate as usize * s.channels as usize * LIMIT_SECONDS as usize;
    let all = if s.sample_format == hound::SampleFormat::Float {
        r.samples::<f32>()
            .take(max)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?
    } else {
        let scale = (1i64 << (s.bits_per_sample - 1)) as f32;
        r.samples::<i32>()
            .take(max)
            .map(|v| v.map(|n| n as f32 / scale))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?
    };
    Ok((
        all.chunks_exact(s.channels as usize)
            .map(|f| f.iter().sum::<f32>() / f.len() as f32)
            .collect(),
        s.sample_rate,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_dc_and_count() {
        let x = resample(&vec![0.25; 4800], 48000);
        assert_eq!(x.len(), 1600);
        assert!(x.iter().all(|p| (*p - 0.25).abs() < 1e-4));
    }
    #[test]
    fn fixed_modes_bypass_lid_and_auto_silence_is_empty() {
        let m = model().unwrap();
        let silence = vec![0.0; RATE as usize];
        for lang in ["ru", "uk", "en"] {
            let result = recognize(&m, &silence, RATE, lang).unwrap();
            assert_eq!(result.language.as_deref(), Some(lang));
            assert!(result.text.is_empty());
            assert!(m.lid.get().is_none());
        }
        assert!(recognize(&m, &silence, RATE, "invalid").is_err());
        let result = recognize(&m, &silence, RATE, "auto").unwrap();
        assert!(result.text.is_empty());
        assert!(result.language.is_none());
        assert!(m.lid.get().is_some());
    }

    #[test]
    fn punctuation_join() {
        let word = |text: &str, join| Word {
            text: text.into(),
            start: 0.0,
            end: 0.0,
            join,
        };
        assert_eq!(
            words_text([word("Привет", false), word(",", true), word("мир!", false)]),
            "Привет, мир!"
        );
    }
}
