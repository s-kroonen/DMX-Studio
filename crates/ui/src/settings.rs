//! The stored settings, `settings.json`: the blackout key (FR-020, data-model.md "Settings").

use serde::{Deserialize, Serialize};

/// The largest `settings.json` the app reads (64 KiB); `apps/studio` reads one byte more at most.
pub const SETTINGS_LIMIT: usize = 64 * 1024;

/// The format version this build reads and writes.
const FORMAT_VERSION: u64 = 1;

/// The settings of one user on one computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Settings {
    /// The key that switches blackout on (research R-7).
    pub blackout_key: BlackoutKey,
}

/// A key with the modifiers it needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlackoutKey {
    /// The key.
    pub key: egui::Key,
    /// Ctrl (Cmd on a Mac) held.
    pub ctrl: bool,
    /// Alt held.
    pub alt: bool,
    /// Shift held.
    pub shift: bool,
}

impl Default for BlackoutKey {
    /// Escape, without modifiers (owner, 2026-12-08).
    fn default() -> Self {
        Self {
            key: egui::Key::Escape,
            ctrl: false,
            alt: false,
            shift: false,
        }
    }
}

impl BlackoutKey {
    /// The key of a key press.
    pub fn from_press(key: egui::Key, modifiers: egui::Modifiers) -> Self {
        Self {
            key,
            ctrl: modifiers.command || modifiers.ctrl,
            alt: modifiers.alt,
            shift: modifiers.shift,
        }
    }

    /// True for a key that typing or moving in a text field needs, without Ctrl or Alt: taken
    /// before the panels, it would break typing (FR-020). Only Escape and the F keys are free
    /// on their own.
    pub fn is_typing(self) -> bool {
        if self.ctrl || self.alt {
            return false;
        }
        !(self.key == egui::Key::Escape || is_function_key(self.key))
    }

    /// The key as the operator reads it: `Ctrl+Alt+Shift+F2`.
    pub fn label(self) -> String {
        let mut text = String::new();
        for (held, name) in [
            (self.ctrl, "Ctrl+"),
            (self.alt, "Alt+"),
            (self.shift, "Shift+"),
        ] {
            if held {
                text.push_str(name);
            }
        }
        text.push_str(self.key.name());
        text
    }
}

fn is_function_key(key: egui::Key) -> bool {
    key.name()
        .strip_prefix('F')
        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SettingsFile {
    format_version: u64,
    blackout_key: StoredKey,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredKey {
    key: String,
    ctrl: bool,
    alt: bool,
    shift: bool,
}

#[derive(Deserialize)]
struct VersionOnly {
    format_version: u64,
}

/// Reads `settings.json`; `None` is a missing file. Anything that does not read gives the
/// defaults (Escape) and a notice that says why; a missing file gives the defaults alone.
pub fn read(bytes: Option<&[u8]>) -> (Settings, Option<String>) {
    let Some(bytes) = bytes else {
        return (Settings::default(), None);
    };
    match parse(bytes) {
        Ok(settings) => (settings, None),
        Err(reason) => (
            Settings::default(),
            Some(format!(
                "settings.json {reason}: the blackout key is Escape."
            )),
        ),
    }
}

fn parse(bytes: &[u8]) -> Result<Settings, String> {
    if bytes.len() > SETTINGS_LIMIT {
        return Err("is larger than 64 KiB".into());
    }
    if let Ok(VersionOnly { format_version }) = serde_json::from_slice(bytes)
        && format_version != FORMAT_VERSION
    {
        return Err(format!(
            "has format version {format_version}, this app reads {FORMAT_VERSION}"
        ));
    }
    let file: SettingsFile =
        serde_json::from_slice(bytes).map_err(|e| format!("does not read ({e})"))?;
    let key = egui::Key::from_name(&file.blackout_key.key)
        .ok_or_else(|| format!("names an unknown key '{}'", file.blackout_key.key))?;
    let blackout_key = BlackoutKey {
        key,
        ctrl: file.blackout_key.ctrl,
        alt: file.blackout_key.alt,
        shift: file.blackout_key.shift,
    };
    if blackout_key.is_typing() {
        return Err(format!(
            "names {}, a key typing needs",
            blackout_key.label()
        ));
    }
    Ok(Settings { blackout_key })
}

/// The bytes of `settings.json`.
pub fn to_bytes(settings: &Settings) -> Vec<u8> {
    let key = settings.blackout_key;
    let file = SettingsFile {
        format_version: FORMAT_VERSION,
        blackout_key: StoredKey {
            key: key.key.name().to_owned(),
            ctrl: key.ctrl,
            alt: key.alt,
            shift: key.shift,
        },
    };
    serde_json::to_vec_pretty(&file).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn escape() -> Settings {
        Settings::default()
    }

    fn stored(key: &str, ctrl: bool) -> Vec<u8> {
        format!(
            r#"{{"format_version": 1, "blackout_key": {{"key": "{key}", "ctrl": {ctrl}, "alt": false, "shift": false}}}}"#
        )
        .into_bytes()
    }

    #[test]
    fn safety_missing_settings_give_escape_without_a_notice() {
        assert_eq!(read(None), (escape(), None));
        assert_eq!(escape().blackout_key.key, egui::Key::Escape);
    }

    #[test]
    fn safety_broken_settings_give_escape() {
        let too_large = vec![b' '; SETTINGS_LIMIT + 1];
        let later = br#"{"format_version": 2, "blackout_key": {"key": "F2", "ctrl": false, "alt": false, "shift": false}}"#;
        let unknown_field = br#"{"format_version": 1, "blackout_key": {"key": "F2", "ctrl": false, "alt": false, "shift": false}, "theme": "light"}"#;
        let cases: [(&str, &[u8]); 7] = [
            ("broken", b"not json"),
            ("too large", &too_large),
            ("format version 2", later),
            ("unknown field", unknown_field),
            ("unknown key", &stored("Nokey", false)),
            ("typing key", &stored("A", false)),
            ("space", &stored("Space", false)),
        ];
        for (name, bytes) in cases {
            let (settings, notice) = read(Some(bytes));
            assert_eq!(settings, escape(), "{name}");
            let notice = notice.unwrap_or_else(|| panic!("{name} gives no notice"));
            assert!(notice.contains("Escape"), "{name}: {notice}");
        }
    }

    #[test]
    fn safety_stored_key_comes_back() {
        for (key, ctrl) in [("F2", false), ("A", true), ("Escape", false)] {
            let (settings, notice) = read(Some(&stored(key, ctrl)));
            assert_eq!(notice, None, "{key}");
            assert_eq!(settings.blackout_key.key.name(), key);
            assert_eq!(settings.blackout_key.ctrl, ctrl);
            assert_eq!(read(Some(&to_bytes(&settings))), (settings, None));
        }
    }

    #[test]
    fn safety_typing_keys_need_ctrl_or_alt() {
        use egui::{Key, Modifiers};
        for key in [
            Key::A,
            Key::Z,
            Key::Num0,
            Key::Space,
            Key::Enter,
            Key::Tab,
            Key::Backspace,
            Key::Delete,
            Key::ArrowUp,
            Key::ArrowDown,
            Key::ArrowLeft,
            Key::ArrowRight,
            Key::Home,
            Key::Minus,
        ] {
            assert!(
                BlackoutKey::from_press(key, Modifiers::NONE).is_typing(),
                "{key:?}"
            );
            assert!(
                BlackoutKey::from_press(key, Modifiers::SHIFT).is_typing(),
                "Shift+{key:?}"
            );
            assert!(
                !BlackoutKey::from_press(key, Modifiers::CTRL).is_typing(),
                "Ctrl+{key:?}"
            );
            assert!(
                !BlackoutKey::from_press(key, Modifiers::ALT).is_typing(),
                "Alt+{key:?}"
            );
        }
        for key in [Key::Escape, Key::F1, Key::F12, Key::F20] {
            assert!(
                !BlackoutKey::from_press(key, Modifiers::NONE).is_typing(),
                "{key:?}"
            );
        }
    }

    #[test]
    fn key_label_names_the_modifiers() {
        let key = BlackoutKey::from_press(egui::Key::F2, egui::Modifiers::CTRL);
        assert_eq!(key.label(), "Ctrl+F2");
        assert_eq!(BlackoutKey::default().label(), "Escape");
    }
}
