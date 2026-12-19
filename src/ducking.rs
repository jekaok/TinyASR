//! Temporary per-session ducking. The same EXE runs a tiny mixer worker when
//! requested. Its stdin closes if the tray process dies, so the worker can undo
//! its changes even when the tray process cannot run cleanup.
use std::{
    collections::HashMap,
    io::{self, Read, Write},
    os::windows::process::CommandExt,
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver, RecvTimeoutError},
    thread,
    time::{Duration, Instant},
};
use windows::{
    core::Interface,
    Win32::{
        Foundation::S_OK,
        Media::Audio::{
            eRender, AudioSessionStateActive, IAudioSessionControl2, IAudioSessionManager2,
            IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
        },
        System::Com::{
            CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
            COINIT_MULTITHREADED,
        },
    },
};

const ARG: &str = "--ducking-worker";
const START: u8 = b'+';
const STOP: u8 = b'-';
const FACTOR: f32 = 0.10;
const EPS: f32 = 0.001;
const IDLE: Duration = Duration::from_secs(15);
const REFRESH: Duration = Duration::from_millis(280);
const MAX_DUCK: Duration = Duration::from_secs(63);

#[derive(Default)]
pub struct Ducker {
    worker: Option<(Child, ChildStdin)>,
}
impl Ducker {
    pub fn start(&mut self) -> io::Result<()> {
        if let Some((proc, _)) = self.worker.as_mut() {
            if proc.try_wait()?.is_some() {
                self.worker.take();
            }
        }
        if self.worker.is_none() {
            let mut proc = Command::new(std::env::current_exe()?)
                .arg(ARG)
                .arg(std::process::id().to_string())
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(0x08000000) // CREATE_NO_WINDOW
                .spawn()?;
            let stdin = proc
                .stdin
                .take()
                .ok_or_else(|| io::Error::other("worker pipe missing"))?;
            self.worker = Some((proc, stdin));
        }
        self.send(START)
    }
    pub fn stop(&mut self) {
        let _ = self.send(STOP);
    }
    pub fn shutdown(&mut self) {
        self.stop();
        self.worker.take(); // closes pipe; the worker restores on EOF
    }
    fn send(&mut self, msg: u8) -> io::Result<()> {
        if let Some((_, stdin)) = self.worker.as_mut() {
            if let Err(err) = stdin.write_all(&[msg]) {
                self.worker.take();
                return Err(err);
            }
        }
        Ok(())
    }
}

trait Volume {
    fn read(&self) -> Option<f32>;
    fn write(&self, level: f32) -> bool;
}
impl Volume for ISimpleAudioVolume {
    fn read(&self) -> Option<f32> {
        unsafe { self.GetMasterVolume().ok().filter(|v| v.is_finite()) }
    }
    fn write(&self, level: f32) -> bool {
        unsafe { self.SetMasterVolume(level, std::ptr::null()).is_ok() }
    }
}

struct Lease<V: Volume> {
    volume: V,
    before: f32,
    applied: f32,
}
impl<V: Volume> Lease<V> {
    fn start(volume: V) -> Option<Self> {
        let before = volume.read()?;
        if !(EPS..=1.0).contains(&before) {
            return None;
        }
        let applied = before * FACTOR;
        volume.write(applied).then_some(Self {
            volume,
            before,
            applied,
        })
    }
}
impl<V: Volume> Drop for Lease<V> {
    fn drop(&mut self) {
        for attempt in 0..3 {
            match self.volume.read() {
                // Never replace a new level set by the user or another app.
                Some(current) if (current - self.applied).abs() > EPS => return,
                Some(_) => {
                    if self.volume.write(self.before) {
                        return;
                    }
                }
                None => {}
            }
            if attempt < 2 {
                thread::sleep(Duration::from_millis(10));
            }
        }
    }
}

trait Mixer {
    fn refresh(&mut self);
    fn restore(&mut self);
}
struct WindowsMixer {
    devices: IMMDeviceEnumerator,
    tray_pid: u32,
    active: HashMap<(String, String), Lease<ISimpleAudioVolume>>,
}
impl Mixer for WindowsMixer {
    fn refresh(&mut self) {
        unsafe {
            let Ok(devs) = self
                .devices
                .EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)
            else {
                return;
            };
            let Ok(count) = devs.GetCount() else { return };
            for i in 0..count {
                let Ok(dev) = devs.Item(i) else { continue };
                let Ok(id) = dev.GetId() else { continue };
                let name = take_string(id);
                let Some(name) = name else { continue };
                let Ok(manager) = dev.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else {
                    continue;
                };
                let Ok(sessions) = manager.GetSessionEnumerator() else {
                    continue;
                };
                let Ok(count) = sessions.GetCount() else {
                    continue;
                };
                for j in 0..count {
                    let Ok(session) = sessions.GetSession(j) else {
                        continue;
                    };
                    if session.GetState().ok() != Some(AudioSessionStateActive) {
                        continue;
                    }
                    let Ok(control) = session.cast::<IAudioSessionControl2>() else {
                        continue;
                    };
                    let Ok(pid) = control.GetProcessId() else {
                        continue;
                    };
                    if pid == self.tray_pid || pid == 0 || control.IsSystemSoundsSession() == S_OK {
                        continue;
                    }
                    let Ok(instance) = control.GetSessionInstanceIdentifier() else {
                        continue;
                    };
                    let Some(instance) = take_string(instance) else {
                        continue;
                    };
                    let entry = self.active.entry((name.clone(), instance));
                    if let std::collections::hash_map::Entry::Vacant(slot) = entry {
                        let Ok(volume) = session.cast::<ISimpleAudioVolume>() else {
                            continue;
                        };
                        if volume.GetMute().ok().is_none_or(|v| v.as_bool()) {
                            continue;
                        }
                        if let Some(lease) = Lease::start(volume) {
                            slot.insert(lease);
                        }
                    }
                }
            }
        }
    }
    fn restore(&mut self) {
        self.active.clear();
    }
}

unsafe fn take_string(s: windows::core::PWSTR) -> Option<String> {
    if s.is_null() {
        return None;
    }
    let result = s.to_string().ok();
    CoTaskMemFree(Some(s.0.cast()));
    result
}

fn control(rx: Receiver<u8>, mix: &mut impl Mixer, max: Duration, refresh: Duration) {
    let mut until: Option<Instant> = None;
    loop {
        if until.is_some_and(|at| Instant::now() >= at) {
            mix.restore();
            until = None;
        }
        let delay = match until {
            Some(at) => refresh.min(at.saturating_duration_since(Instant::now())),
            None => IDLE,
        };
        match rx.recv_timeout(delay) {
            Ok(START) if until.is_none() => {
                until = Some(Instant::now() + max);
                mix.refresh();
            }
            Ok(STOP) => {
                if until.take().is_some() {
                    mix.restore();
                }
            }
            Ok(_) => {}
            Err(RecvTimeoutError::Timeout) if until.is_some() => {
                if until.is_some_and(|at| Instant::now() < at) {
                    mix.refresh();
                }
            }
            Err(_) => break,
        }
    }
    if until.is_some() {
        mix.restore();
    }
}

struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}
pub fn maybe_worker(args: &[std::ffi::OsString]) -> bool {
    if !args.get(1).is_some_and(|a| a == ARG) {
        return false;
    }
    if let Some(pid) = args
        .get(2)
        .and_then(|a| a.to_str())
        .and_then(|a| a.parse().ok())
    {
        worker(pid);
    }
    true
}
struct Serial(windows_sys::Win32::Foundation::HANDLE);
impl Serial {
    fn acquire() -> Option<Self> {
        use windows_sys::Win32::{
            Foundation::{CloseHandle, WAIT_ABANDONED, WAIT_OBJECT_0},
            System::Threading::{CreateMutexW, WaitForSingleObject},
        };
        let name = crate::wide("Local\\TinyASR.Ducking.v1");
        unsafe {
            let mutex = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
            if mutex.is_null() {
                return None;
            }
            match WaitForSingleObject(mutex, 1_500) {
                WAIT_OBJECT_0 | WAIT_ABANDONED => Some(Self(mutex)),
                _ => {
                    CloseHandle(mutex);
                    None
                }
            }
        }
    }
}
impl Drop for Serial {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::System::Threading::ReleaseMutex(self.0);
            windows_sys::Win32::Foundation::CloseHandle(self.0);
        }
    }
}

fn worker(pid: u32) {
    // A just-restarted tray cannot overlap the old worker's restoration.
    let Some(_serial) = Serial::acquire() else {
        return;
    };
    // Reads only the tray's own control pipe, not keyboard/audio input.
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let input = io::stdin();
        let mut input = input.lock();
        let mut msg = [0];
        while input.read_exact(&mut msg).is_ok() {
            if tx.send(msg[0]).is_err() {
                break;
            }
        }
        // The OS closes the pipe if the tray process exits or is killed.
    });
    unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
            return;
        }
        let _com = Apartment;
        let Ok(devices) = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) else {
            return;
        };
        control(
            rx,
            &mut WindowsMixer {
                devices,
                tray_pid: pid,
                active: HashMap::new(),
            },
            MAX_DUCK,
            REFRESH,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, rc::Rc};

    #[derive(Clone)]
    struct Fake(Rc<Cell<f32>>, Rc<Cell<u32>>);
    impl Fake {
        fn at(value: f32) -> Self {
            Self(Rc::new(Cell::new(value)), Rc::new(Cell::new(0)))
        }
    }
    impl Volume for Fake {
        fn read(&self) -> Option<f32> {
            Some(self.0.get())
        }
        fn write(&self, value: f32) -> bool {
            self.0.set(value);
            self.1.set(self.1.get() + 1);
            true
        }
    }
    struct Mix(Fake, Option<Lease<Fake>>);
    impl Mixer for Mix {
        fn refresh(&mut self) {
            if self.1.is_none() {
                self.1 = Lease::start(self.0.clone());
            }
        }
        fn restore(&mut self) {
            self.1.take();
        }
    }
    #[test]
    fn scales_each_current_level_and_does_not_override_manual_changes() {
        let a = Fake::at(0.5);
        let b = Fake::at(0.8);
        let a_lease = Lease::start(a.clone()).unwrap();
        let b_lease = Lease::start(b.clone()).unwrap();
        assert!((a.0.get() - 0.05).abs() < EPS);
        assert!((b.0.get() - 0.08).abs() < EPS);
        b.0.set(0.42);
        drop(a_lease);
        drop(b_lease);
        assert_eq!(a.0.get(), 0.5);
        assert_eq!(b.0.get(), 0.42);
    }
    #[test]
    fn stop_repeat_and_unexpected_pipe_eof_restore() {
        for (messages, expected_writes) in [
            (vec![], 0),
            (vec![START], 2),
            (vec![START, STOP], 2),
            (vec![START, START, STOP, START], 4),
        ] {
            let audio = Fake::at(0.7);
            let (tx, rx) = mpsc::channel();
            for m in messages {
                tx.send(m).unwrap();
            }
            drop(tx);
            control(rx, &mut Mix(audio.clone(), None), MAX_DUCK, REFRESH);
            assert_eq!(audio.0.get(), 0.7);
            assert_eq!(audio.1.get(), expected_writes);
        }
    }
    #[test]
    #[ignore = "requires a Windows render endpoint; only uses a new private silent session"]
    fn real_private_session_restores_volume() {
        use windows::Win32::{Media::Audio::eMultimedia, System::Com::CoCreateGuid};
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap();
            let _com = Apartment;
            let devices: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).unwrap();
            let dev = devices
                .GetDefaultAudioEndpoint(eRender, eMultimedia)
                .unwrap();
            let manager: IAudioSessionManager2 = dev.Activate(CLSCTX_ALL, None).unwrap();
            let id = CoCreateGuid().unwrap();
            let volume = manager.GetSimpleAudioVolume(Some(&id), 0).unwrap();
            let before = volume.GetMasterVolume().unwrap();
            let lease = Lease::start(volume.clone()).unwrap();
            assert!((volume.GetMasterVolume().unwrap() - before * FACTOR).abs() < EPS);
            drop(lease);
            assert!((volume.GetMasterVolume().unwrap() - before).abs() < EPS);
        }
    }

    #[test]
    fn expiring_lease_restores_even_without_stop_message() {
        let audio = Fake::at(0.7);
        let (tx, rx) = mpsc::channel();
        tx.send(START).unwrap();
        drop(tx);
        control(rx, &mut Mix(audio.clone(), None), Duration::ZERO, REFRESH);
        assert_eq!(audio.0.get(), 0.7);
        assert_eq!(audio.1.get(), 2);
    }
}
