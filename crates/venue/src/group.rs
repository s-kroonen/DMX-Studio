//! Groups: a name and a set of fixtures. A group never changes a fixture's output (FR-009).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{Id, Item, Problem};

/// The colour a group gets when its own is not `#rrggbb`.
const FALLBACK_COLOR: &str = "#ffffff";

/// A named set of fixtures.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    /// Identifier.
    pub id: Id,
    /// Name for the operator.
    pub name: String,
    /// Colour in the UI, `#rrggbb`.
    pub color: String,
    /// Members.
    pub fixtures: Vec<Id>,
}

impl Group {
    /// The group as it loads: members that exist, each once, and a valid colour; every
    /// change is a warning.
    pub fn settle(&self, exists: impl Fn(&Id) -> bool) -> (Self, Vec<Problem>) {
        let item = || Item::Group(self.id.clone());
        let mut problems = Vec::new();
        let mut seen = BTreeSet::new();
        let mut fixtures = Vec::new();
        for member in &self.fixtures {
            if !exists(member) {
                problems.push(Problem::warning(
                    item(),
                    format!("fixture {member} does not exist; the group loads without it"),
                ));
            } else if !seen.insert(member.clone()) {
                problems.push(Problem::warning(
                    item(),
                    format!("fixture {member} is listed twice"),
                ));
            } else {
                fixtures.push(member.clone());
            }
        }
        let color = if is_color(&self.color) {
            self.color.clone()
        } else {
            problems.push(Problem::warning(
                item(),
                format!(
                    "colour '{}' is not #rrggbb; {FALLBACK_COLOR} is used",
                    self.color
                ),
            ));
            FALLBACK_COLOR.to_owned()
        };
        let group = Self {
            id: self.id.clone(),
            name: self.name.clone(),
            color,
            fixtures,
        };
        (group, problems)
    }
}

fn is_color(text: &str) -> bool {
    text.len() == 7 && text.starts_with('#') && text[1..].chars().all(|c| c.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(text: &str) -> Id {
        Id::new(text).unwrap()
    }

    fn group(members: &[&str], color: &str) -> Group {
        Group {
            id: id("all"),
            name: "All lights".into(),
            color: color.into(),
            fixtures: members.iter().map(|m| id(m)).collect(),
        }
    }

    #[test]
    fn valid_group_loads_unchanged() {
        let g = group(&["a", "b"], "#ff0000");
        let (settled, problems) = g.settle(|_| true);
        assert_eq!(settled, g);
        assert!(problems.is_empty());
    }

    #[test]
    fn missing_fixture_loads_without_it_and_warns() {
        let (settled, problems) =
            group(&["a", "gone", "b"], "#ff0000").settle(|m| m.as_str() != "gone");
        assert_eq!(settled.fixtures, [id("a"), id("b")]);
        assert_eq!(problems.len(), 1);
        assert!(!problems[0].is_error() && problems[0].reason.contains("gone"));
    }

    #[test]
    fn duplicate_member_is_kept_once_with_a_warning() {
        let (settled, problems) = group(&["a", "a"], "#ff0000").settle(|_| true);
        assert_eq!(settled.fixtures, [id("a")]);
        assert!(problems.iter().all(|p| !p.is_error()));
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn wrong_colour_loads_as_white_with_a_warning() {
        for color in ["red", "#ff00", "#gg0000", ""] {
            let (settled, problems) = group(&[], color).settle(|_| true);
            assert_eq!(settled.color, FALLBACK_COLOR);
            assert!(problems.iter().all(|p| !p.is_error()), "{color}");
        }
    }
}
