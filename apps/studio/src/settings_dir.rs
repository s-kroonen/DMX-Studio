//! The settings folder of the user (contracts/ui-crate.md "Settings folder", research R-4).

use std::ffi::OsString;
use std::path::PathBuf;

/// The settings folder of this user on this system; `None` when the environment names none.
pub fn settings_dir() -> Option<PathBuf> {
    from_env(|name| std::env::var_os(name), cfg!(windows))
}

/// The settings folder from the environment variables `get` returns.
fn from_env(get: impl Fn(&str) -> Option<OsString>, windows: bool) -> Option<PathBuf> {
    let set = |name: &str| {
        get(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    if windows {
        return set("APPDATA").map(|folder| folder.join("DMX Studio"));
    }
    set("XDG_CONFIG_HOME")
        .filter(|folder| folder.is_absolute())
        .or_else(|| set("HOME").map(|home| home.join(".config")))
        .map(|folder| folder.join("dmx-studio"))
}

#[cfg(test)]
mod tests {
    use super::from_env;
    use std::ffi::OsString;
    use std::path::PathBuf;

    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<OsString> {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| OsString::from(value))
        }
    }

    #[test]
    fn windows_uses_appdata() {
        let folder = from_env(env(&[("APPDATA", r"C:\Users\op\AppData\Roaming")]), true);
        assert_eq!(
            folder,
            Some(PathBuf::from(r"C:\Users\op\AppData\Roaming").join("DMX Studio"))
        );
        assert_eq!(from_env(env(&[]), true), None);
    }

    /// A folder that is absolute on the system running the test: `is_absolute` follows the host,
    /// and on Windows a path without a drive letter is relative.
    const ABSOLUTE_CFG: &str = if cfg!(windows) { r"C:\cfg" } else { "/cfg" };

    #[test]
    fn linux_uses_xdg_config_home_then_home() {
        let both = env(&[("XDG_CONFIG_HOME", ABSOLUTE_CFG), ("HOME", "/home/op")]);
        assert_eq!(
            from_env(both, false),
            Some(PathBuf::from(ABSOLUTE_CFG).join("dmx-studio"))
        );
        let home = env(&[("HOME", "/home/op")]);
        assert_eq!(
            from_env(home, false),
            Some(PathBuf::from("/home/op/.config/dmx-studio"))
        );
    }

    #[test]
    fn empty_or_relative_xdg_config_home_falls_back_to_home() {
        let empty = env(&[("XDG_CONFIG_HOME", ""), ("HOME", "/home/op")]);
        assert_eq!(
            from_env(empty, false),
            Some(PathBuf::from("/home/op/.config/dmx-studio"))
        );
        let relative = env(&[("XDG_CONFIG_HOME", "cfg"), ("HOME", "/home/op")]);
        assert_eq!(
            from_env(relative, false),
            Some(PathBuf::from("/home/op/.config/dmx-studio"))
        );
        assert_eq!(from_env(env(&[]), false), None);
    }
}
