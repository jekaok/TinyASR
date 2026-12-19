use std::{ffi::OsString, io, os::windows::ffi::OsStrExt, path::Path};
use winreg::{
    enums::{HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE},
    RegKey,
};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "TinyASR";

fn command(exe: &Path) -> io::Result<OsString> {
    let mut out = OsString::from("\"");
    out.push(exe);
    out.push("\"");
    if out.encode_wide().count() > 260 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "startup command is too long",
        ));
    }
    Ok(out)
}

pub fn enabled() -> io::Result<bool> {
    let user = RegKey::predef(HKEY_CURRENT_USER);
    match user.open_subkey_with_flags(RUN, KEY_QUERY_VALUE) {
        Ok(key) => registered(&key),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

fn registered(key: &RegKey) -> io::Result<bool> {
    match key.get_raw_value(NAME) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

fn write(key: &RegKey, value: Option<&OsString>) -> io::Result<()> {
    match value {
        Some(cmd) => key.set_value(NAME, cmd),
        None => match key.delete_value(NAME) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        },
    }
}

pub fn set_enabled(enabled: bool) -> io::Result<()> {
    let user = RegKey::predef(HKEY_CURRENT_USER);
    if enabled {
        let exe = std::env::current_exe()?;
        let cmd = command(&exe)?;
        let (key, _) = user.create_subkey_with_flags(RUN, KEY_SET_VALUE)?;
        write(&key, Some(&cmd))
    } else {
        match user.open_subkey_with_flags(RUN, KEY_SET_VALUE) {
            Ok(key) => write(&key, None),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_command_quotes_spaces_and_keeps_unicode() {
        let path = r"C:\Example Tools\Мои утилиты\TinyASR.exe";
        assert_eq!(
            command(Path::new(path)).unwrap(),
            format!("\"{path}\"").as_str()
        );
        let long = format!("C:\\{}.exe", "a".repeat(260));
        assert_eq!(
            command(Path::new(&long)).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
    }

    #[test]
    fn registration_and_removal_are_idempotent() {
        // Isolated scratch registry key; never touches the real Startup list.
        let user = RegKey::predef(HKEY_CURRENT_USER);
        let name = format!(r"Software\TinyASR-Test-{}", std::process::id());
        struct Cleanup<'a>(&'a RegKey, &'a str);
        impl Drop for Cleanup<'_> {
            fn drop(&mut self) {
                let _ = self.0.delete_subkey(self.1);
            }
        }
        let _cleanup = Cleanup(&user, &name);
        let (key, _) = user.create_subkey(&name).unwrap();
        assert!(!registered(&key).unwrap());
        let cmd = command(Path::new(r"C:\My tools\TinyASR.exe")).unwrap();
        write(&key, Some(&cmd)).unwrap();
        write(&key, Some(&cmd)).unwrap();
        assert!(registered(&key).unwrap());
        assert_eq!(key.get_value::<OsString, _>(NAME).unwrap(), cmd);
        write(&key, None).unwrap();
        write(&key, None).unwrap();
        assert!(!registered(&key).unwrap());
    }
}
