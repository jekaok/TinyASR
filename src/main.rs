#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(non_snake_case)]
mod autostart;
mod ducking;
mod speech;
mod ui;
use ui::UiLanguage;
#[cfg(not(windows))]
compile_error!("TinyASR Dictation targets Windows.");
use std::{
    cell::RefCell,
    fs,
    mem::{size_of, zeroed},
    path::{Path, PathBuf},
    ptr::{copy_nonoverlapping, null, null_mut},
    sync::{
        atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::Relaxed},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    System::{
        DataExchange::*,
        LibraryLoader::GetModuleHandleW,
        Memory::*,
        Threading::{CreateMutexW, GetCurrentProcessId, GetCurrentThreadId},
    },
    UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
};
#[link(name = "winmm")]
extern "system" {
    fn PlaySoundW(sound: *const u16, module: HMODULE, flags: u32) -> i32;
}
const APP_ICON_ID: usize = 101;

unsafe fn app_tray_icon() -> HICON {
    let icon = LoadImageW(
        GetModuleHandleW(null()),
        APP_ICON_ID as *const u16,
        IMAGE_ICON,
        GetSystemMetrics(SM_CXSMICON),
        GetSystemMetrics(SM_CYSMICON),
        LR_SHARED,
    );
    if icon.is_null() {
        LoadIconW(null_mut(), IDI_APPLICATION)
    } else {
        icon
    }
}

#[test]
fn app_icon_resource_is_loadable() {
    use windows_sys::Win32::System::LibraryLoader::FindResourceW;
    unsafe {
        let module = GetModuleHandleW(null());
        assert!(!FindResourceW(module, APP_ICON_ID as *const u16, 14usize as *const u16).is_null());
        assert_ne!(app_tray_icon(), LoadIconW(null_mut(), IDI_APPLICATION));
    }
}

const TRAY: u32 = WM_APP + 1;
const KEY_DOWN: u32 = WM_APP + 2;
const KEY_UP: u32 = WM_APP + 3;
const BIND: u32 = WM_APP + 4;
const TICK: usize = 1;
const PASTE_TICK: usize = 2;
const PASTE_POLL_MS: u32 = 50;
const PASTE_GRACE_MS: u64 = 1150;
const DEFAULT_KEY: u32 = VK_LCONTROL as u32;
const MOD_DOWN: u32 = WM_APP + 5;
const MOD_UP: u32 = WM_APP + 6;
const MOD_CANCEL: u32 = WM_APP + 7;
const MOD_RECORD: u32 = 1;
const MOD_LEARN: u32 = 2;
const MOD_CHORD: u32 = 3;
const MOD_DELAY_MS: u64 = 160;
static MOD_KEY: AtomicU32 = AtomicU32::new(0);
static MOD_PHASE: AtomicU32 = AtomicU32::new(0);
static PASSED_KEY: AtomicU32 = AtomicU32::new(0);
static WINDOW: AtomicIsize = AtomicIsize::new(0);
static KEY: AtomicU32 = AtomicU32::new(DEFAULT_KEY);
static HELD: AtomicBool = AtomicBool::new(false);
static LEARN: AtomicBool = AtomicBool::new(false);
static EAT_UP: AtomicU32 = AtomicU32::new(0);
static TASKBAR: AtomicU32 = AtomicU32::new(0);
thread_local! { static STATE:RefCell<Option<App>>=const {RefCell::new(None)}; }

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn into_wide(dst: &mut [u16], s: &str) {
    let n = dst.len().saturating_sub(1);
    for (to, from) in dst[..n].iter_mut().zip(s.encode_utf16()) {
        *to = from;
    }
}
const SOUND_CUES: [[&[u8]; 2]; 4] = [
    [
        include_bytes!("../sounds/01-Felt-start.wav"),
        include_bytes!("../sounds/01-Felt-stop.wav"),
    ],
    [
        include_bytes!("../sounds/02-Wood-start.wav"),
        include_bytes!("../sounds/02-Wood-stop.wav"),
    ],
    [
        include_bytes!("../sounds/03-Rubber-start.wav"),
        include_bytes!("../sounds/03-Rubber-stop.wav"),
    ],
    [
        include_bytes!("../sounds/04-Round-Pop-start.wav"),
        include_bytes!("../sounds/04-Round-Pop-stop.wav"),
    ],
];

fn cue(choice: usize, start: bool) {
    const SND_ASYNC: u32 = 0x0001;
    const SND_NODEFAULT: u32 = 0x0002;
    const SND_MEMORY: u32 = 0x0004;
    let sound = SOUND_CUES[choice][if start { 0 } else { 1 }];
    // Static storage keeps the WAV valid until asynchronous playback ends.
    unsafe {
        PlaySoundW(
            sound.as_ptr().cast(),
            null_mut(),
            SND_ASYNC | SND_NODEFAULT | SND_MEMORY,
        );
    }
}

#[test]
fn embedded_cues_are_short_distinct_and_unclipped() {
    let mut unique = std::collections::HashSet::new();
    for (pair, durations) in SOUND_CUES
        .into_iter()
        .zip([[68, 74], [59, 65], [61, 67], [73, 79]])
    {
        for (wav, duration) in pair.into_iter().zip(durations) {
            assert!(unique.insert(wav));
            let mut reader = hound::WavReader::new(std::io::Cursor::new(wav)).unwrap();
            let spec = reader.spec();
            assert_eq!(
                (spec.channels, spec.sample_rate, spec.bits_per_sample),
                (1, 48000, 16)
            );
            assert_eq!(reader.duration() * 1000 / spec.sample_rate, duration);
            let samples: Vec<i16> = reader.samples().collect::<Result<_, _>>().unwrap();
            assert_eq!(samples.first(), Some(&0));
            assert_eq!(samples.last(), Some(&0));
            let peak = samples.iter().map(|x| x.unsigned_abs()).max().unwrap();
            assert!((2000..16000).contains(&peak));
        }
    }
}
fn valid_key(k: u32) -> bool {
    if mouse_button(k) {
        return true;
    }
    (8..=254).contains(&k)
        && ![
            VK_ESCAPE, VK_LWIN, VK_RWIN, VK_PACKET, VK_RMENU, VK_MENU, VK_SHIFT, VK_CONTROL,
        ]
        .iter()
        .any(|&key| k == u32::from(key))
}
fn mouse_button(k: u32) -> bool {
    [VK_MBUTTON, VK_XBUTTON1, VK_XBUTTON2]
        .iter()
        .any(|v| u32::from(*v) == k)
}
fn mouse_press(msg: u32, data: u32) -> Option<(u32, bool)> {
    match msg {
        WM_MBUTTONDOWN | WM_MBUTTONUP => Some((u32::from(VK_MBUTTON), msg == WM_MBUTTONDOWN)),
        WM_XBUTTONDOWN | WM_XBUTTONUP => match (data >> 16) & 0xffff {
            1 => Some((u32::from(VK_XBUTTON1), msg == WM_XBUTTONDOWN)),
            2 => Some((u32::from(VK_XBUTTON2), msg == WM_XBUTTONDOWN)),
            _ => None,
        },
        _ => None,
    }
}
fn pass_through_modifier(k: u32) -> bool {
    [VK_LMENU, VK_LCONTROL, VK_RCONTROL, VK_LSHIFT, VK_RSHIFT]
        .iter()
        .any(|&key| k == u32::from(key))
}
fn key_name(k: u32, ui: UiLanguage) -> String {
    match k as u16 {
        VK_MBUTTON => ui.choose("Нажатие колёсика", "Middle mouse button").into(),
        VK_XBUTTON1 => ui.choose("Боковая кнопка 1", "Mouse side button 1").into(),
        VK_XBUTTON2 => ui.choose("Боковая кнопка 2", "Mouse side button 2").into(),
        VK_RMENU => ui.choose("Правый Alt", "Right Alt").into(),
        VK_LMENU => ui.choose("Левый Alt", "Left Alt").into(),
        VK_LCONTROL => ui.choose("Левый Ctrl", "Left Ctrl").into(),
        VK_RCONTROL => ui.choose("Правый Ctrl", "Right Ctrl").into(),
        VK_LSHIFT => ui.choose("Левый Shift", "Left Shift").into(),
        VK_RSHIFT => ui.choose("Правый Shift", "Right Shift").into(),
        _ => {
            let sc = unsafe { MapVirtualKeyW(k, MAPVK_VK_TO_VSC_EX) };
            let extended = if sc & 0xff00 != 0 { 1 << 24 } else { 0 };
            let mut b = [0u16; 64];
            let n = unsafe {
                GetKeyNameTextW(
                    ((sc & 0xff) << 16 | extended) as i32,
                    b.as_mut_ptr(),
                    b.len() as i32,
                )
            };
            if n > 0 {
                String::from_utf16_lossy(&b[..n as usize])
            } else {
                format!("VK {k:#04X}")
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Config {
    key: u32,
    lang: String,
    ui: UiLanguage,
    sound: bool,
    sound_choice: usize,
    autostart_initialized: bool,
    ducking: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            key: DEFAULT_KEY,
            lang: "ru".into(),
            ui: UiLanguage::default(),
            sound: true,
            sound_choice: 0,
            autostart_initialized: false,
            ducking: true,
        }
    }
}
impl Config {
    fn parse(data: &str) -> Self {
        let mut c = Self::default();
        for line in data.lines() {
            if let Some((k, v)) = line.trim().split_once('=') {
                let v = v.trim();
                match k.trim() {
                    "ui_language" => {
                        if let Some(language) = UiLanguage::parse(v) {
                            c.ui = language;
                        }
                    }
                    "hotkey_vk" => {
                        if let Ok(n) = v.parse() {
                            if valid_key(n) {
                                c.key = n
                            }
                        }
                    }
                    "language" => {
                        if matches!(v, "ru" | "uk" | "en" | "auto") {
                            c.lang = v.into()
                        }
                    }
                    "autostart_initialized" => c.autostart_initialized = v == "true",
                    "ducking" if matches!(v, "true" | "false") => c.ducking = v == "true",
                    "sound_choice" => {
                        if let Ok(n) = v.parse::<usize>() {
                            if (1..=SOUND_CUES.len()).contains(&n) {
                                c.sound_choice = n - 1;
                            }
                        }
                    }
                    "sound" => {
                        if matches!(v, "true" | "false") {
                            c.sound = v == "true"
                        }
                    }
                    _ => {}
                }
            }
        }
        c
    }
    fn save(&self, p: &Path) -> std::io::Result<()> {
        if let Some(dir) = p.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = p.with_extension("tmp");
        fs::write(&tmp,format!("# TinyASR: Windows virtual-key number; language = ru, uk, en, auto\nhotkey_vk={}\nlanguage={}\nui_language={}\nsound={}\nsound_choice={}\nautostart_initialized={}\nducking={}\n",self.key,self.lang,self.ui.code(),self.sound,self.sound_choice + 1,self.autostart_initialized,self.ducking))?;
        fs::rename(tmp, p)
    }
}
fn config_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir())
        .join("TinyASR")
        .join("config.ini")
}

#[derive(Clone, Copy)]
struct Target {
    top: HWND,
    focus: HWND,
    pid: u32,
}
impl Target {
    unsafe fn read(top: HWND) -> Option<Self> {
        if top.is_null() || GetForegroundWindow() != top {
            return None;
        }
        let mut pid = 0;
        let tid = GetWindowThreadProcessId(top, &mut pid);
        if tid == 0 || pid == GetCurrentProcessId() {
            return None;
        }
        let mut g: GUITHREADINFO = zeroed();
        g.cbSize = size_of::<GUITHREADINFO>() as u32;
        if GetGUIThreadInfo(tid, &mut g) == 0 {
            return None;
        }
        Some(Self {
            top,
            focus: g.hwndFocus,
            pid,
        })
    }
    unsafe fn still(self) -> bool {
        !self.focus.is_null()
            && Self::read(self.top).is_some_and(|t| t.focus == self.focus && t.pid == self.pid)
    }
}

struct Job {
    pcm: Vec<f32>,
    rate: u32,
    lang: String,
}
enum Reply {
    Ready,
    Error,
    RecognitionError,
    Text(String),
}
struct Active {
    audio: speech::Recording,
    start: Instant,
    target: Option<Target>,
}
struct Pending {
    text: String,
    target: Option<Target>,
    deadline: Instant,
}
struct App {
    cfg: Config,
    ducker: ducking::Ducker,
    path: PathBuf,
    ready: bool,
    engine_failed: bool,
    active: Option<Active>,
    processing: bool,
    destination: Option<Target>,
    pending: Option<Pending>,
    no_speech_until: Option<Instant>,
    bind_until: Option<Instant>,
    mod_pending: Option<(Instant, HWND)>,
    jobs: mpsc::SyncSender<Job>,
    replies: mpsc::Receiver<Reply>,
}
impl App {
    fn new() -> Self {
        let path = config_path();
        let cfg = fs::read_to_string(&path)
            .map(|t| Config::parse(&t))
            .unwrap_or_default();
        if !path.exists() {
            let _ = cfg.save(&path);
        }
        KEY.store(cfg.key, Relaxed);
        let (jobs, rx) = mpsc::sync_channel::<Job>(1);
        let (sender, replies) = mpsc::channel();
        thread::spawn(move || {
            let m = match speech::model() {
                Ok(m) => m,
                Err(_) => {
                    let _ = sender.send(Reply::Error);
                    return;
                }
            };
            if sender.send(Reply::Ready).is_err() {
                return;
            }
            while let Ok(job) = rx.recv() {
                let reply = match speech::recognize(&m, &job.pcm, job.rate, &job.lang) {
                    Ok(result) => Reply::Text(result.text),
                    Err(_) => Reply::RecognitionError,
                };
                if sender.send(reply).is_err() {
                    break;
                }
            }
        });
        Self {
            cfg,
            ducker: ducking::Ducker::default(),
            path,
            ready: false,
            engine_failed: false,
            active: None,
            processing: false,
            destination: None,
            pending: None,
            no_speech_until: None,
            bind_until: None,
            mod_pending: None,
            jobs,
            replies,
        }
    }
    unsafe fn tray(&self, hwnd: HWND, action: u32) -> bool {
        let mut data: NOTIFYICONDATAW = zeroed();
        data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = hwnd;
        data.uID = 1;
        data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        data.uCallbackMessage = TRAY;
        let t = self.cfg.ui.text();
        let (ico, state) = if self.engine_failed {
            (IDI_ERROR, t.model_error)
        } else if self.active.is_some() {
            (IDI_WARNING, t.recording)
        } else if self.processing || !self.ready {
            (IDI_INFORMATION, t.processing)
        } else if self.bind_until.is_some() {
            (IDI_QUESTION, t.binder)
        } else if self.no_speech_until.is_some() {
            (IDI_APPLICATION, t.no_speech)
        } else {
            (IDI_APPLICATION, t.ready)
        };
        data.hIcon = if ico == IDI_APPLICATION {
            app_tray_icon()
        } else {
            LoadIconW(null_mut(), ico)
        };
        into_wide(
            &mut data.szTip,
            &format!(
                "TinyASR · {state} · {}",
                key_name(self.cfg.key, self.cfg.ui)
            ),
        );
        Shell_NotifyIconW(action, &data) != 0
    }
    unsafe fn note(&self, hwnd: HWND, message: &str) {
        let mut data: NOTIFYICONDATAW = zeroed();
        data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = hwnd;
        data.uID = 1;
        data.uFlags = NIF_INFO;
        data.dwInfoFlags = NIIF_INFO | NIIF_NOSOUND;
        into_wide(&mut data.szInfoTitle, "TinyASR");
        into_wide(&mut data.szInfo, message);
        Shell_NotifyIconW(NIM_MODIFY, &data);
    }
    unsafe fn save(&self, hwnd: HWND) {
        if self.cfg.save(&self.path).is_err() {
            self.note(hwnd, self.cfg.ui.text().save_error);
        }
    }
    unsafe fn begin(&mut self, hwnd: HWND, target: HWND) {
        if self.active.is_some()
            || self.processing
            || self.pending.is_some()
            || self.bind_until.is_some()
            || self.engine_failed
        {
            return;
        }
        match speech::Recording::new() {
            Ok(audio) => {
                self.no_speech_until = None;
                if self.cfg.ducking {
                    let _ = self.ducker.start();
                }
                self.active = Some(Active {
                    audio,
                    start: Instant::now(),
                    target: Target::read(target),
                });
                self.tray(hwnd, NIM_MODIFY);
                if self.cfg.sound {
                    cue(self.cfg.sound_choice, true);
                }
            }
            Err(_) => self.note(hwnd, self.cfg.ui.text().mic_error),
        }
    }
    unsafe fn end(&mut self, hwnd: HWND, error: bool) {
        let Some(active) = self.active.take() else {
            return;
        };
        self.ducker.stop();
        let (pcm, rate) = active.audio.finish();
        if self.cfg.sound {
            cue(self.cfg.sound_choice, false);
        }
        if error {
            self.note(hwnd, self.cfg.ui.text().recording_error);
        } else if pcm.len() >= rate as usize / 6 {
            self.destination = active.target;
            if self
                .jobs
                .try_send(Job {
                    pcm,
                    rate,
                    lang: self.cfg.lang.clone(),
                })
                .is_ok()
            {
                self.processing = true;
            } else {
                self.note(hwnd, self.cfg.ui.text().recognition_error);
                self.destination = None;
            }
        }
        self.tray(hwnd, NIM_MODIFY);
    }
    unsafe fn cancel_modifier(&mut self, hwnd: HWND) {
        self.mod_pending = None;
        if self.active.take().is_some() {
            self.ducker.stop();
            if self.cfg.sound {
                cue(self.cfg.sound_choice, false);
            }
            self.tray(hwnd, NIM_MODIFY);
        }
    }
    unsafe fn tick(&mut self, hwnd: HWND) {
        if self.no_speech_until.is_some_and(|at| Instant::now() >= at) {
            self.no_speech_until = None;
            self.tray(hwnd, NIM_MODIFY);
        }
        if let Some((at, target)) = self.mod_pending {
            if MOD_PHASE.load(Relaxed) != MOD_RECORD {
                self.mod_pending = None;
            } else if Instant::now() >= at {
                self.mod_pending = None;
                if GetForegroundWindow() == target {
                    self.begin(hwnd, target);
                }
            }
        }
        if self.bind_until.is_some_and(|at| Instant::now() >= at) {
            self.bind_until = None;
            LEARN.store(false, Relaxed);
            self.tray(hwnd, NIM_MODIFY);
        }
        if self.active.as_ref().is_some_and(|r| r.audio.failed()) {
            self.end(hwnd, true);
        } else if self
            .active
            .as_ref()
            .is_some_and(|r| r.start.elapsed() >= Duration::from_secs(speech::LIMIT_SECONDS as u64))
        {
            self.end(hwnd, false);
        }
        while let Ok(msg) = self.replies.try_recv() {
            match msg {
                Reply::Ready => {
                    self.ready = true;
                    self.tray(hwnd, NIM_MODIFY);
                }
                Reply::Error => {
                    self.engine_failed = true;
                    self.processing = false;
                    self.destination = None;
                    self.tray(hwnd, NIM_MODIFY);
                    self.note(hwnd, self.cfg.ui.text().model_load_error);
                }
                Reply::RecognitionError => {
                    self.processing = false;
                    self.destination = None;
                    self.tray(hwnd, NIM_MODIFY);
                    self.note(hwnd, self.cfg.ui.text().recognition_error);
                }
                Reply::Text(text) => {
                    self.processing = false;
                    let target = self.destination.take();
                    if text.is_empty() {
                        // A quiet tooltip, not a system notification.
                        self.no_speech_until = Some(Instant::now() + Duration::from_secs(5));
                    } else {
                        self.no_speech_until = None;
                        self.pending = Some(Pending {
                            text,
                            target,
                            deadline: Instant::now() + Duration::from_millis(PASTE_GRACE_MS),
                        });
                        SetTimer(hwnd, PASTE_TICK, PASTE_POLL_MS, None);
                    }
                    self.tray(hwnd, NIM_MODIFY);
                }
            }
        }
        self.try_paste(hwnd);
    }
    unsafe fn try_paste(&mut self, hwnd: HWND) {
        self.try_paste_pending(hwnd);
        if self.pending.is_none() {
            KillTimer(hwnd, PASTE_TICK);
        }
    }
    unsafe fn try_paste_pending(&mut self, hwnd: HWND) {
        let Some(p) = self.pending.take() else { return; };
        let timed_out = Instant::now() >= p.deadline;
        let ready = !timed_out && p.target.is_some_and(|t| t.still()) && !modifiers_down();
        if !ready && !timed_out && p.target.is_some() {
            self.pending = Some(p);
            return;
        }
        if !clipboard(hwnd, &p.text) {
            if !timed_out {
                self.pending = Some(p);
            } else {
                self.note(hwnd, self.cfg.ui.text().clipboard_error);
            }
            return;
        }
        if !ready || Instant::now() >= p.deadline {
            self.note(hwnd, self.cfg.ui.text().copied);
        } else if p.target.is_some_and(|t| t.still()) && !modifiers_down() {
            // Never retry after asking Windows to deliver a shortcut: its target
            // may have received some or all of the key events.
            if !paste() {
                self.note(hwnd, self.cfg.ui.text().copied);
            }
        } else {
            self.pending = Some(p);
        }
    }

    unsafe fn bind(&mut self, hwnd: HWND, v: u32) {
        self.bind_until = None;
        if valid_key(v) {
            self.cfg.key = v;
            KEY.store(v, Relaxed);
            self.save(hwnd);
            self.note(
                hwnd,
                &format!(
                    "{}: {}",
                    self.cfg.ui.text().shortcut,
                    key_name(v, self.cfg.ui)
                ),
            );
        }
        self.tray(hwnd, NIM_MODIFY);
    }
    unsafe fn init_autostart(&mut self, hwnd: HWND) {
        if self.cfg.autostart_initialized {
            return;
        }
        // Save the one-time decision first. Later user/Windows changes are not overridden.
        self.cfg.autostart_initialized = true;
        if self.cfg.save(&self.path).is_err() {
            self.cfg.autostart_initialized = false;
            self.note(hwnd, self.cfg.ui.text().autostart_save_error);
        } else if autostart::set_enabled(true).is_err() {
            self.note(hwnd, self.cfg.ui.text().autostart_enable_error);
        }
    }

    unsafe fn menu(&mut self, hwnd: HWND) {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        let busy = self.active.is_some() || self.processing || self.pending.is_some();
        let t = self.cfg.ui.text();
        let line = if self.active.is_some() {
            t.recording_menu
        } else if self.processing {
            t.recognizing_menu
        } else {
            t.idle_menu
        };
        AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, wide(line).as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(
            menu,
            MF_STRING | if busy { MF_GRAYED } else { 0 },
            1,
            wide(&format!(
                "{}: {}…",
                t.shortcut,
                key_name(self.cfg.key, self.cfg.ui)
            ))
            .as_ptr(),
        );
        let langs = CreatePopupMenu();
        if !langs.is_null() {
            for (i, (code, title)) in [
                ("ru", "Русский"),
                ("uk", "Українська"),
                ("en", "English"),
                ("auto", t.auto_language),
            ]
            .into_iter()
            .enumerate()
            {
                AppendMenuW(
                    langs,
                    MF_STRING | if self.cfg.lang == code { MF_CHECKED } else { 0 },
                    10 + i,
                    wide(title).as_ptr(),
                );
            }
            AppendMenuW(
                menu,
                MF_POPUP | if busy { MF_GRAYED } else { 0 },
                langs as usize,
                wide(t.speech_language).as_ptr(),
            );
        }
        append_ui_language_menu(menu, self.cfg.ui);
        let sounds = CreatePopupMenu();
        if !sounds.is_null() {
            AppendMenuW(
                sounds,
                MF_STRING | if self.cfg.sound { MF_CHECKED } else { 0 },
                2,
                wide(t.enable_sounds).as_ptr(),
            );
            AppendMenuW(sounds, MF_SEPARATOR, 0, null());
            for (i, label) in t.sound_labels.iter().enumerate() {
                AppendMenuW(
                    sounds,
                    MF_STRING | if busy { MF_GRAYED } else { 0 },
                    20 + i,
                    wide(label).as_ptr(),
                );
            }
            CheckMenuRadioItem(
                sounds,
                20,
                23,
                20 + self.cfg.sound_choice as u32,
                MF_BYCOMMAND,
            );
            if AppendMenuW(menu, MF_POPUP, sounds as usize, wide(t.sounds).as_ptr()) == 0 {
                DestroyMenu(sounds);
            }
        }
        AppendMenuW(
            menu,
            MF_STRING | if self.cfg.ducking { MF_CHECKED } else { 0 },
            5,
            wide(t.ducking).as_ptr(),
        );
        let auto = autostart::enabled();
        let auto_flags = match auto.as_ref() {
            Ok(true) => MF_CHECKED,
            Ok(false) => 0,
            Err(_) => MF_GRAYED,
        };
        AppendMenuW(
            menu,
            MF_STRING | auto_flags,
            4,
            wide(t.windows_startup).as_ptr(),
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(menu, MF_STRING, 3, wide(t.exit).as_ptr());
        let mut pt: POINT = zeroed();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let id = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            0,
            hwnd,
            null(),
        );
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
        match id {
            1 if !busy => {
                self.bind_until = Some(Instant::now() + Duration::from_secs(15));
                LEARN.store(true, Relaxed);
                self.tray(hwnd, NIM_MODIFY);
                self.note(hwnd, t.binding_hint);
            }
            2 => {
                self.cfg.sound = !self.cfg.sound;
                self.save(hwnd);
            }
            3 => {
                PostMessageW(hwnd, WM_CLOSE, 0, 0);
            }
            4 => {
                if let Ok(enabled) = auto {
                    if autostart::set_enabled(!enabled).is_err() {
                        self.note(hwnd, t.autostart_change_error);
                    }
                }
            }
            5 => {
                self.cfg.ducking = !self.cfg.ducking;
                if !self.cfg.ducking {
                    self.ducker.shutdown();
                }
                self.save(hwnd);
            }
            20..=23 if !busy => {
                self.cfg.sound_choice = (id - 20) as usize;
                self.save(hwnd);
            }
            30 | 31 => {
                self.cfg.ui = if id == 30 {
                    UiLanguage::Russian
                } else {
                    UiLanguage::English
                };
                self.save(hwnd);
                self.tray(hwnd, NIM_MODIFY);
            }
            10..=13 if !busy => {
                self.cfg.lang = ["ru", "uk", "en", "auto"][(id - 10) as usize].into();
                self.save(hwnd);
            }
            _ => {}
        }
    }
}

unsafe fn append_ui_language_menu(menu: HMENU, ui: UiLanguage) {
    let submenu = CreatePopupMenu();
    if submenu.is_null() {
        return;
    }
    AppendMenuW(submenu, MF_STRING, 30, wide("Русский").as_ptr());
    AppendMenuW(submenu, MF_STRING, 31, wide("English").as_ptr());
    CheckMenuRadioItem(submenu, 30, 31, ui.choose(30, 31), MF_BYCOMMAND);
    if AppendMenuW(
        menu,
        MF_POPUP,
        submenu as usize,
        wide(ui.text().interface_language).as_ptr(),
    ) == 0
    {
        DestroyMenu(submenu);
    }
}
unsafe fn modifiers_down() -> bool {
    [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
        .into_iter()
        .any(|v| GetAsyncKeyState(i32::from(v)) < 0)
}
unsafe fn clipboard(hwnd: HWND, text: &str) -> bool {
    let buf = wide(text);
    let mem = GlobalAlloc(GMEM_MOVEABLE, buf.len() * 2);
    if mem.is_null() {
        return false;
    }
    let raw = GlobalLock(mem);
    if raw.is_null() {
        GlobalFree(mem);
        return false;
    }
    copy_nonoverlapping(buf.as_ptr(), raw.cast::<u16>(), buf.len());
    GlobalUnlock(mem);
    if OpenClipboard(hwnd) == 0 {
        GlobalFree(mem);
        return false;
    }
    let ok = EmptyClipboard() != 0 && !SetClipboardData(13, mem).is_null(); // CF_UNICODETEXT
    CloseClipboard();
    if !ok {
        GlobalFree(mem);
    }
    ok
}
unsafe fn paste() -> bool {
    fn key(v: u16, up: bool) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: v,
                    wScan: 0,
                    dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }
    let a = [
        key(VK_CONTROL, false),
        key(0x56, false),
        key(0x56, true),
        key(VK_CONTROL, true),
    ];
    SendInput(a.len() as u32, a.as_ptr(), size_of::<INPUT>() as i32) == a.len() as u32
}
unsafe extern "system" fn hook(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == 0 {
        let k = &*(l as *const KBDLLHOOKSTRUCT);
        let down = w == WM_KEYDOWN as usize || w == WM_SYSKEYDOWN as usize;
        let up = w == WM_KEYUP as usize || w == WM_SYSKEYUP as usize;
        if (k.flags & LLKHF_INJECTED) == 0 && (down || up) {
            let vk = k.vkCode;
            let hwnd = WINDOW.load(Relaxed) as HWND;
            if !hwnd.is_null() {
                if EAT_UP.load(Relaxed) == vk {
                    if up {
                        EAT_UP.store(0, Relaxed);
                    }
                    return 1;
                }
                let mod_key = MOD_KEY.load(Relaxed);
                if mod_key != 0 && down && vk != mod_key {
                    if MOD_PHASE.swap(MOD_CHORD, Relaxed) == MOD_RECORD {
                        PostMessageW(hwnd, MOD_CANCEL, 0, 0);
                    }
                }
                if pass_through_modifier(vk)
                    && (mod_key == vk || LEARN.load(Relaxed) || vk == KEY.load(Relaxed))
                {
                    if down && mod_key == 0 && !modifiers_down() {
                        let phase = if LEARN.load(Relaxed) {
                            MOD_LEARN
                        } else {
                            MOD_RECORD
                        };
                        MOD_KEY.store(vk, Relaxed);
                        MOD_PHASE.store(phase, Relaxed);
                        if phase == MOD_RECORD {
                            PostMessageW(hwnd, MOD_DOWN, 0, GetForegroundWindow() as isize);
                        }
                    } else if up && mod_key == vk {
                        let phase = MOD_PHASE.swap(0, Relaxed);
                        MOD_KEY.store(0, Relaxed);
                        if phase == MOD_RECORD {
                            PostMessageW(hwnd, MOD_UP, 0, 0);
                        }
                        if phase == MOD_LEARN && LEARN.swap(false, Relaxed) {
                            PostMessageW(hwnd, BIND, vk as usize, 0);
                        }
                    }
                    // Give the OS the original modifier events; never synthesize Alt+Tab.
                    return CallNextHookEx(null_mut(), code, w, l);
                }
                if LEARN.load(Relaxed) {
                    if down && !modifiers_down() && (valid_key(vk) || vk == VK_ESCAPE as u32) {
                        LEARN.store(false, Relaxed);
                        EAT_UP.store(vk, Relaxed);
                        PostMessageW(hwnd, BIND, vk as usize, 0);
                        return 1;
                    }
                    // Leave invalid keys and modified combinations to Windows.
                    return CallNextHookEx(null_mut(), code, w, l);
                }
                if PASSED_KEY.load(Relaxed) == vk {
                    if up {
                        PASSED_KEY.store(0, Relaxed);
                    }
                    return CallNextHookEx(null_mut(), code, w, l);
                }
                if vk == KEY.load(Relaxed) {
                    if down {
                        if HELD.load(Relaxed) {
                            return 1;
                        } // autorepeat of a captured press
                        if !modifiers_down() {
                            HELD.store(true, Relaxed);
                            PostMessageW(hwnd, KEY_DOWN, 0, GetForegroundWindow() as isize);
                            return 1;
                        }
                        PASSED_KEY.store(vk, Relaxed);
                    } else if up && HELD.swap(false, Relaxed) {
                        PostMessageW(hwnd, KEY_UP, 0, 0);
                        return 1;
                    }
                }
            }
        }
    }
    CallNextHookEx(null_mut(), code, w, l)
}
unsafe extern "system" fn mouse_hook(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == 0 {
        let item = &*(l as *const MSLLHOOKSTRUCT);
        if item.flags & LLMHF_INJECTED == 0 {
            let hwnd = WINDOW.load(Relaxed) as HWND;
            if !hwnd.is_null() {
                let msg = w as u32;
                if MOD_KEY.load(Relaxed) != 0
                    && matches!(
                        msg,
                        WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN
                    )
                {
                    if MOD_PHASE.swap(MOD_CHORD, Relaxed) == MOD_RECORD {
                        PostMessageW(hwnd, MOD_CANCEL, 0, 0);
                    }
                }
                if let Some((vk, down)) = mouse_press(msg, item.mouseData) {
                    if EAT_UP.load(Relaxed) == vk {
                        if !down {
                            EAT_UP.store(0, Relaxed);
                        }
                        return 1;
                    }
                    if LEARN.load(Relaxed) {
                        if down && !modifiers_down() {
                            LEARN.store(false, Relaxed);
                            EAT_UP.store(vk, Relaxed);
                            PostMessageW(hwnd, BIND, vk as usize, 0);
                            return 1;
                        }
                    } else if vk == KEY.load(Relaxed) {
                        if down && !modifiers_down() {
                            if !HELD.swap(true, Relaxed) {
                                PostMessageW(hwnd, KEY_DOWN, 0, GetForegroundWindow() as isize);
                            }
                            return 1;
                        } else if !down && HELD.swap(false, Relaxed) {
                            PostMessageW(hwnd, KEY_UP, 0, 0);
                            return 1;
                        }
                    }
                }
            }
        }
    }
    CallNextHookEx(null_mut(), code, w, l)
}
unsafe extern "system" fn wnd(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg == WM_DESTROY {
        PostQuitMessage(0);
        return 0;
    }
    if msg == WM_CLOSE {
        DestroyWindow(hwnd);
        return 0;
    }
    let handled = STATE.with(|cell| {
        let Ok(mut state) = cell.try_borrow_mut() else {
            return false;
        };
        let Some(a) = state.as_mut() else {
            return false;
        };
        match msg {
            TRAY if l == WM_LBUTTONUP as isize || l == WM_RBUTTONUP as isize => a.menu(hwnd),
            KEY_DOWN => a.begin(hwnd, l as HWND),
            KEY_UP => a.end(hwnd, false),
            MOD_DOWN => {
                a.mod_pending = Some((
                    Instant::now() + Duration::from_millis(MOD_DELAY_MS),
                    l as HWND,
                ))
            }
            MOD_UP => {
                a.mod_pending = None;
                a.end(hwnd, false);
            }
            MOD_CANCEL => a.cancel_modifier(hwnd),
            BIND => a.bind(hwnd, w as u32),
            WM_TIMER if w == TICK => a.tick(hwnd),
            WM_TIMER if w == PASTE_TICK => a.try_paste(hwnd),
            m if m != 0 && m == TASKBAR.load(Relaxed) => {
                a.tray(hwnd, NIM_ADD);
            }
            _ => return false,
        }
        true
    });
    if handled {
        0
    } else {
        DefWindowProcW(hwnd, msg, w, l)
    }
}

unsafe fn tray_main() -> Result<(), String> {
    let ui = fs::read_to_string(config_path())
        .map(|data| Config::parse(&data).ui)
        .unwrap_or_default();
    let mutex = CreateMutexW(null(), 0, wide("Local\\TinyASR.Dictation.v1").as_ptr());
    let winerr = GetLastError();
    if mutex.is_null() {
        return Err(ui.text().start_error.into());
    }
    if winerr == ERROR_ALREADY_EXISTS {
        CloseHandle(mutex);
        return Ok(());
    }
    let result = run_window(ui);
    CloseHandle(mutex);
    result
}
unsafe fn run_window(ui: UiLanguage) -> Result<(), String> {
    let h = GetModuleHandleW(null());
    let name = wide("TinyASR.Dictation.Window");
    let mut wc: WNDCLASSW = zeroed();
    wc.lpfnWndProc = Some(wnd);
    wc.hInstance = h;
    wc.lpszClassName = name.as_ptr();
    if RegisterClassW(&wc) == 0 {
        return Err(ui.text().class_error.into());
    }
    let hwnd = CreateWindowExW(
        WS_EX_TOOLWINDOW,
        name.as_ptr(),
        wide("TinyASR").as_ptr(),
        WS_OVERLAPPED,
        0,
        0,
        0,
        0,
        null_mut(),
        null_mut(),
        h,
        null(),
    );
    if hwnd.is_null() {
        return Err(ui.text().window_error.into());
    }
    WINDOW.store(hwnd as isize, Relaxed);
    TASKBAR.store(
        RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
        Relaxed,
    );
    let (hook_ready, hook_result) = mpsc::sync_channel(1);
    let key_thread = thread::spawn(move || unsafe {
        let mut m: MSG = zeroed();
        PeekMessageW(&mut m, null_mut(), 0, 0, PM_NOREMOVE);
        let hhook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook), GetModuleHandleW(null()), 0);
        if hhook.is_null() {
            let _ = hook_ready.send(None);
            return;
        }
        let mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), GetModuleHandleW(null()), 0);
        if mouse.is_null() {
            UnhookWindowsHookEx(hhook);
            let _ = hook_ready.send(None);
            return;
        }
        if hook_ready.send(Some(GetCurrentThreadId())).is_ok() {
            while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        UnhookWindowsHookEx(mouse);
        UnhookWindowsHookEx(hhook);
    });
    let Ok(Some(key_tid)) = hook_result.recv() else {
        let _ = key_thread.join();
        DestroyWindow(hwnd);
        return Err(ui.text().hook_error.into());
    };
    let mut app = App::new();
    let icon = app.tray(hwnd, NIM_ADD);
    if !icon {
        PostThreadMessageW(key_tid, WM_QUIT, 0, 0);
        let _ = key_thread.join();
        DestroyWindow(hwnd);
        return Err(ui.text().tray_error.into());
    }
    app.init_autostart(hwnd);
    STATE.with(|s| *s.borrow_mut() = Some(app));
    SetTimer(hwnd, TICK, 100, None);
    let mut m: MSG = zeroed();
    while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
        TranslateMessage(&m);
        DispatchMessageW(&m);
    }
    WINDOW.store(0, Relaxed);
    PostThreadMessageW(key_tid, WM_QUIT, 0, 0);
    let _ = key_thread.join();
    STATE.with(|s| {
        if let Some(app) = s.borrow_mut().take() {
            app.tray(hwnd, NIM_DELETE);
        }
    });
    Ok(())
}

fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    if ducking::maybe_worker(&args) {
        return;
    }
    if args.get(1).is_some_and(|v| v == "--transcribe") {
        if args.len() != 5 {
            std::process::exit(2);
        }
        let input = PathBuf::from(&args[2]);
        let output = PathBuf::from(&args[3]);
        let lang = args[4].to_string_lossy();
        if !matches!(lang.as_ref(), "ru" | "uk" | "en" | "auto") {
            std::process::exit(2);
        }
        let start = Instant::now();
        let result = speech::model().and_then(|m| {
            let loaded_ms = start.elapsed().as_millis();
            let (audio, rate) = speech::wav(&input)?;
            let now = Instant::now();
            let result = speech::recognize(&m, &audio, rate, &lang)?;
            let text = result.text;
            let selected = result.language.as_deref().unwrap_or("none");
            let confidence = result.confidence.map_or_else(|| "n/a".to_owned(), |c| format!("{c:.4}"));
            Ok(format!(
                "languages={:?}\nselected_language={selected}\nconfidence={confidence}\nload_ms={loaded_ms}\nrecognition_ms={}\n{text}\n",
                m.langs(),
                now.elapsed().as_millis()
            ))
        });
        match result {
            Ok(report) => {
                if fs::write(output, report).is_err() {
                    std::process::exit(1);
                }
            }
            Err(e) => {
                let _ = fs::write(output, format!("error={e}"));
                std::process::exit(1);
            }
        }
        return;
    }
    unsafe {
        if let Err(e) = tray_main() {
            MessageBoxW(
                null_mut(),
                wide(&e).as_ptr(),
                wide("TinyASR").as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn click_mapping() {
        assert_eq!(
            mouse_press(WM_MBUTTONDOWN, 0),
            Some((u32::from(VK_MBUTTON), true))
        );
        assert_eq!(
            mouse_press(WM_MBUTTONUP, 0),
            Some((u32::from(VK_MBUTTON), false))
        );
        assert_eq!(
            mouse_press(WM_XBUTTONDOWN, 1 << 16),
            Some((u32::from(VK_XBUTTON1), true))
        );
        assert_eq!(
            mouse_press(WM_XBUTTONUP, 2 << 16),
            Some((u32::from(VK_XBUTTON2), false))
        );
        assert_eq!(mouse_press(WM_LBUTTONDOWN, 0), None);
        assert_eq!(mouse_press(WM_RBUTTONDOWN, 0), None);
        assert_eq!(mouse_press(WM_MOUSEWHEEL, 120 << 16), None);
    }
    #[test]
    fn sound_selection_round_trips_without_changing_mute() {
        let mut path = std::env::temp_dir();
        path.push(format!("tinyasr-sound-test-{}.ini", std::process::id()));
        for n in 1..=4 {
            let cfg = Config::parse(&format!("hotkey_vk=162\nsound=false\nsound_choice={n}"));
            assert_eq!(cfg.sound_choice, n - 1);
            assert!(!cfg.sound);
            cfg.save(&path).unwrap();
            let saved = fs::read_to_string(&path).unwrap();
            assert_eq!(Config::parse(&saved), cfg);
            assert!(!cfg.autostart_initialized);
            let initialized = Config {
                autostart_initialized: true,
                ..cfg
            };
            initialized.save(&path).unwrap();
            assert_eq!(
                Config::parse(&fs::read_to_string(&path).unwrap()),
                initialized
            );
        }
        fs::remove_file(path).unwrap();
        for n in ["0", "5", "-1", "bad", ""] {
            assert_eq!(Config::parse(&format!("sound_choice={n}")).sound_choice, 0);
        }
        assert_eq!(Config::parse("sound=true").sound_choice, 0);
    }

    #[test]
    fn ducking_is_on_by_default_and_honors_explicit_off() {
        assert!(Config::default().ducking);
        assert!(!Config::parse("ducking=false").ducking);
        assert!(Config::parse("ducking=1").ducking);
        assert!(Config::parse("ducking=true").ducking);
    }

    #[test]
    fn interface_language_is_independent_and_persists() {
        assert_eq!(Config::parse("language=en").ui, UiLanguage::Russian);
        assert_eq!(Config::parse("ui_language=uk").ui, UiLanguage::Russian);
        let cfg = Config::parse("language=uk\nui_language=en\nhotkey_vk=119\nducking=false");
        assert_eq!(cfg.ui, UiLanguage::English);
        assert_eq!(cfg.lang, "uk");
        let path = std::env::temp_dir().join(format!("tinyasr-ui-test-{}.ini", std::process::id()));
        cfg.save(&path).unwrap();
        assert_eq!(Config::parse(&fs::read_to_string(&path).unwrap()), cfg);
        fs::remove_file(path).unwrap();
        assert_eq!(key_name(u32::from(VK_LCONTROL), cfg.ui), "Left Ctrl");
    }

    #[test]
    fn win32_interface_language_menu_has_both_options_and_correct_selection() {
        unsafe {
            for (ui, expected_title, checked) in [
                (UiLanguage::Russian, "Язык интерфейса", 30),
                (UiLanguage::English, "Interface language", 31),
            ] {
                let menu = CreatePopupMenu();
                assert!(!menu.is_null());
                append_ui_language_menu(menu, ui);
                let mut label = [0u16; 64];
                let len = GetMenuStringW(
                    menu,
                    0,
                    label.as_mut_ptr(),
                    label.len() as i32,
                    MF_BYPOSITION,
                );
                assert_eq!(
                    String::from_utf16_lossy(&label[..len as usize]),
                    expected_title
                );
                let submenu = GetSubMenu(menu, 0);
                assert!(!submenu.is_null());
                assert_eq!(GetMenuItemCount(submenu), 2);
                assert_ne!(GetMenuState(submenu, checked, MF_BYCOMMAND) & MF_CHECKED, 0);
                assert_eq!(
                    GetMenuState(submenu, 61 - checked, MF_BYCOMMAND) & MF_CHECKED,
                    0
                );
                DestroyMenu(menu);
            }
        }
    }

    #[test]
    fn validates_config() {
        for button in [VK_MBUTTON, VK_XBUTTON1, VK_XBUTTON2] {
            assert!(valid_key(button.into()));
            assert_eq!(
                Config::parse(&format!("hotkey_vk={button}")).key,
                u32::from(button)
            );
        }
        assert!(!valid_key(u32::from(VK_LBUTTON)));
        assert!(!valid_key(u32::from(VK_RBUTTON)));
        assert!(valid_key(u32::from(VK_F1)));
        assert!(valid_key(u32::from(VK_F24)));
        assert!(valid_key(0x41));
        assert!(valid_key(u32::from(VK_SPACE)));
        assert_eq!(Config::default().key, u32::from(VK_LCONTROL));
        assert!(pass_through_modifier(u32::from(VK_LMENU)));
        assert!(pass_through_modifier(u32::from(VK_LCONTROL)));
        assert!(!pass_through_modifier(u32::from(VK_F9)));
        for denied in [VK_ESCAPE, VK_RMENU, VK_LWIN, VK_RWIN, VK_PACKET, VK_CONTROL] {
            assert!(!valid_key(denied.into()));
            let config = Config::parse(&format!("hotkey_vk={denied}"));
            assert_eq!(config.key, DEFAULT_KEY);
        }
        let c = Config::parse("hotkey_vk=119\nlanguage=uk\nsound=false");
        assert_eq!(
            c,
            Config {
                key: 119,
                lang: "uk".into(),
                ui: UiLanguage::Russian,
                sound: false,
                sound_choice: 0,
                autostart_initialized: false,
                ducking: true,
            }
        );
        assert_eq!(
            Config::parse("hotkey_vk=27\nlanguage=xx\nsound=oops"),
            Config::default()
        );
    }
}
