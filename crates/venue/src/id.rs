//! Identifiers that double as file names on Windows and Linux (research R-8).

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The longest identifier.
const MAX_LEN: usize = 64;

/// Names Windows refuses as file names, whatever the extension.
const RESERVED: [&str; 24] = [
    "con", "prn", "aux", "nul", "com0", "com1", "com2", "com3", "com4", "com5", "com6", "com7",
    "com8", "com9", "lpt0", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// True when Windows treats the name as a device: the part before the first `.` is a reserved
/// name, in any case (`con`, `CON.json`, `com3.x.json`).
pub(crate) fn is_reserved(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).to_ascii_lowercase();
    RESERVED.contains(&stem.as_str())
}

/// An identifier of a profile, fixture, group, zone or venue: 1 to 64 characters from
/// `a–z 0–9 - _`, starting with a letter or digit, never a Windows reserved name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id(String);

/// The reason an identifier is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum IdError {
    /// Empty or longer than 64 characters.
    #[error("identifier '{0}' must have 1 to {MAX_LEN} characters")]
    Length(String),
    /// A character outside `a–z 0–9 - _`, or a first character that is not a letter or digit.
    #[error(
        "identifier '{0}' may only hold a-z, 0-9, '-' and '_', and starts with a letter or digit"
    )]
    Characters(String),
    /// A name Windows does not allow as a file name.
    #[error("identifier '{0}' is a name Windows reserves")]
    Reserved(String),
}

impl Id {
    /// Checks the text and makes an identifier of it.
    pub fn new(text: &str) -> Result<Self, IdError> {
        if text.is_empty() || text.len() > MAX_LEN {
            return Err(IdError::Length(text.to_owned()));
        }
        let allowed =
            |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_';
        let first_ok = text
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
        if !first_ok || !text.chars().all(allowed) {
            return Err(IdError::Characters(text.to_owned()));
        }
        if is_reserved(text) {
            return Err(IdError::Reserved(text.to_owned()));
        }
        Ok(Self(text.to_owned()))
    }

    /// Makes a valid identifier from any text: lower case, other characters as `-`, cut to
    /// 64 characters. Used for identifiers from files of the previous version.
    pub fn clean(text: &str) -> Option<Self> {
        let mapped: String = text
            .chars()
            .map(|c| c.to_ascii_lowercase())
            .map(|c| {
                if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' {
                    c
                } else {
                    '-'
                }
            })
            .collect();
        let trimmed: String = mapped
            .trim_start_matches(['-', '_'])
            .chars()
            .take(MAX_LEN)
            .collect();
        match Self::new(&trimmed) {
            Ok(id) => Some(id),
            Err(IdError::Reserved(_)) => Self::new(&format!("{trimmed}-1")).ok(),
            Err(_) => None,
        }
    }

    /// The identifier used when a name gives none: `venue`.
    pub(crate) fn fallback() -> Self {
        Self("venue".to_owned())
    }

    /// The identifier as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The file name of the item with this identifier.
    pub fn file_name(&self) -> String {
        format!("{}.json", self.0)
    }
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for Id {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for Id {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::new(&text).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_the_identifiers_of_the_v1_file() {
        for text in ["fx-7bfa7442", "generic-rgbw-moving-head-14ch", "all", "a_b"] {
            assert!(Id::new(text).is_ok(), "{text}");
        }
    }

    #[test]
    fn refuses_empty_and_too_long() {
        assert!(matches!(Id::new(""), Err(IdError::Length(_))));
        assert!(matches!(Id::new(&"a".repeat(65)), Err(IdError::Length(_))));
        assert!(Id::new(&"a".repeat(64)).is_ok());
    }

    #[test]
    fn refuses_characters_outside_the_set() {
        for text in ["Upper", "a b", "a/b", "a\\b", "a:b", "a.b", "-a", "_a", "é"] {
            assert!(
                matches!(Id::new(text), Err(IdError::Characters(_))),
                "{text}"
            );
        }
    }

    #[test]
    fn refuses_windows_reserved_names() {
        for text in ["con", "nul", "com1", "lpt1", "prn", "aux"] {
            assert!(matches!(Id::new(text), Err(IdError::Reserved(_))), "{text}");
        }
        assert!(Id::new("console").is_ok());
    }

    #[test]
    fn file_name_adds_json() {
        assert_eq!(Id::new("room-1").unwrap().file_name(), "room-1.json");
    }

    #[test]
    fn clean_makes_valid_identifiers() {
        assert_eq!(
            Id::clean("Moving Head 1").unwrap().as_str(),
            "moving-head-1"
        );
        assert_eq!(Id::clean("CON").unwrap().as_str(), "con-1");
        assert_eq!(Id::clean("--x").unwrap().as_str(), "x");
        assert!(Id::clean("***").is_none());
    }

    #[test]
    fn deserialising_checks_the_rules() {
        assert!(serde_json::from_str::<Id>("\"ok-1\"").is_ok());
        assert!(serde_json::from_str::<Id>("\"Not OK\"").is_err());
    }
}
