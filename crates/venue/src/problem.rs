//! Problems found when a venue is built or loaded (FR-011).

use std::fmt;

use crate::Id;

/// How serious a problem is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// The item works; the operator should look.
    Warning,
    /// The item cannot be used safely: the fixtures it concerns have no output.
    Error,
}

/// The item a problem concerns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// The venue as a whole.
    Venue,
    /// A profile.
    Profile(Id),
    /// A fixture.
    Fixture(Id),
    /// A group.
    Group(Id),
    /// The room.
    Room,
    /// A zone.
    Zone(Id),
    /// A file of the venue folder.
    File(String),
}

/// One problem: its level, the item, the file it came from when known, and the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// Error or warning.
    pub level: Level,
    /// What the problem concerns.
    pub item: Item,
    /// The venue file, when the problem came from loading one.
    pub file: Option<String>,
    /// The reason, for the operator.
    pub reason: String,
}

impl Problem {
    /// An error about an item.
    pub fn error(item: Item, reason: impl Into<String>) -> Self {
        Self {
            level: Level::Error,
            item,
            file: None,
            reason: reason.into(),
        }
    }

    /// A warning about an item.
    pub fn warning(item: Item, reason: impl Into<String>) -> Self {
        Self {
            level: Level::Warning,
            item,
            file: None,
            reason: reason.into(),
        }
    }

    /// The same problem, tied to a file.
    pub fn in_file(mut self, file: impl Into<String>) -> Self {
        self.file = Some(file.into());
        self
    }

    /// True for an error.
    pub fn is_error(&self) -> bool {
        self.level == Level::Error
    }
}

impl fmt::Display for Item {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Venue => write!(f, "venue"),
            Self::Profile(id) => write!(f, "profile {id}"),
            Self::Fixture(id) => write!(f, "fixture {id}"),
            Self::Group(id) => write!(f, "group {id}"),
            Self::Room => write!(f, "room"),
            Self::Zone(id) => write!(f, "zone {id}"),
            Self::File(path) => write!(f, "file {path}"),
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let level = match self.level {
            Level::Error => "error",
            Level::Warning => "warning",
        };
        write!(f, "{level}: {}: {}", self.item, self.reason)?;
        if let Some(file) = &self.file {
            write!(f, " ({file})")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_is_one_line_with_level_item_reason_and_file() {
        let problem = Problem::error(
            Item::Fixture(Id::new("fx-1").unwrap()),
            "profile p is missing",
        )
        .in_file("fixtures.json");
        assert_eq!(
            problem.to_string(),
            "error: fixture fx-1: profile p is missing (fixtures.json)"
        );
        assert!(problem.is_error());
        assert!(!Problem::warning(Item::Room, "x").is_error());
    }
}
