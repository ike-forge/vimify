use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

/// A Windows environment variable holding a path, as the Linux path WSL mounts it at.
/// `None` outside WSL.
pub fn path(name: &str) -> Option<PathBuf> {
    static WINDOWS: OnceLock<Option<Windows>> = OnceLock::new();
    let windows = WINDOWS.get_or_init(Windows::read).as_ref()?;
    let value = windows.env.get(&name.to_ascii_uppercase())?;
    to_linux(value, &windows.drives)
}

struct Windows {
    env: HashMap<String, String>,
    drives: HashMap<char, PathBuf>,
}

impl Windows {
    fn read() -> Option<Self> {
        std::env::var_os("WSL_DISTRO_NAME")?;
        let drives = drives(&fs::read_to_string("/proc/mounts").ok()?);
        let system = drives.get(&'c')?;
        // Not through PATH: WSL may not append the Windows one.
        let output = Command::new(system.join("Windows/System32/cmd.exe"))
            // `/u` prints UTF-16, so values outside the OEM code page survive.
            .args(["/u", "/c", "set"])
            // A Linux cwd makes cmd warn about UNC paths.
            .current_dir(system)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        let units: Vec<u16> = output
            .stdout
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| u16::from_le_bytes(*b))
            .collect();
        let env = parse_env(&String::from_utf16_lossy(&units));
        Some(Self { env, drives })
    }
}

/// `set` output, names upper-cased: Windows ignores their case.
fn parse_env(text: &str) -> HashMap<String, String> {
    text.lines()
        .filter_map(|line| line.trim_end_matches('\r').split_once('='))
        .map(|(name, value)| (name.to_ascii_uppercase(), value.to_owned()))
        .collect()
}

/// Drive letter → mount point, from `/proc/mounts`. WSL 2 mounts drives as 9p with
/// `aname=drvfs`, WSL 1 as `drvfs`.
fn drives(mounts: &str) -> HashMap<char, PathBuf> {
    mounts
        .lines()
        .filter_map(|line| {
            let mut fields = line.split(' ');
            let (source, target, kind) = (fields.next()?, fields.next()?, fields.next()?);
            let options = fields.next().unwrap_or("");
            if kind != "drvfs" && !options.contains("aname=drvfs") {
                return None;
            }
            let source = unescape(source);
            let letter = source.strip_suffix(":\\")?.chars().next()?;
            Some((letter.to_ascii_lowercase(), unescape(target).into()))
        })
        .collect()
}

/// `/proc/mounts` writes space, tab, newline and backslash as octal escapes.
fn unescape(field: &str) -> String {
    let mut out = String::with_capacity(field.len());
    let mut rest = field;
    while let Some(i) = rest.find('\\') {
        out.push_str(&rest[..i]);
        let code = rest
            .get(i + 1..i + 4)
            .and_then(|o| u8::from_str_radix(o, 8).ok());
        match code {
            Some(byte) => {
                out.push(byte as char);
                rest = &rest[i + 4..];
            }
            None => {
                out.push('\\');
                rest = &rest[i + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// `C:\Users\me` → `/mnt/c/Users/me`. A UNC or relative path has no Linux mount.
fn to_linux(value: &str, drives: &HashMap<char, PathBuf>) -> Option<PathBuf> {
    let mut chars = value.chars();
    let letter = chars.next()?.to_ascii_lowercase();
    if chars.next()? != ':' {
        return None;
    }
    let mut path = drives.get(&letter)?.clone();
    path.extend(chars.as_str().split('\\').filter(|s| !s.is_empty()));
    Some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOUNTS: &str = "\
drivers /usr/lib/wsl/drivers 9p ro,nosuid,nodev,noatime,aname=drivers;fmask=222 0 0
C:\\134 /mnt/c 9p rw,noatime,aname=drvfs;path=C:\\;uid=1000 0 0
D:\\134 /mnt/my\\040drive drvfs rw,noatime 0 0
none /mnt/wsl tmpfs rw,relatime 0 0
";

    #[test]
    fn finds_drive_mounts_only() {
        let drives = drives(MOUNTS);
        assert_eq!(drives.len(), 2);
        assert_eq!(drives[&'c'], PathBuf::from("/mnt/c"));
        assert_eq!(drives[&'d'], PathBuf::from("/mnt/my drive"));
    }

    #[test]
    fn converts_drive_paths() {
        let drives = drives(MOUNTS);
        assert_eq!(
            to_linux(r"C:\Users\me\AppData\Roaming", &drives),
            Some("/mnt/c/Users/me/AppData/Roaming".into())
        );
        assert_eq!(to_linux(r"d:\x\", &drives), Some("/mnt/my drive/x".into()));
    }

    #[test]
    fn unmounted_unc_and_relative_paths_have_no_linux_path() {
        let drives = drives(MOUNTS);
        assert_eq!(to_linux(r"E:\x", &drives), None);
        assert_eq!(to_linux(r"\\server\share", &drives), None);
        assert_eq!(to_linux("Users", &drives), None);
    }

    #[test]
    fn env_names_ignore_case() {
        let env = parse_env("APPDATA=C:\\a\r\nProgramFiles=C:\\Program Files\r\nnoise\r\n");
        assert_eq!(env["APPDATA"], r"C:\a");
        assert_eq!(env["PROGRAMFILES"], r"C:\Program Files");
        assert_eq!(env.len(), 2);
    }
}
