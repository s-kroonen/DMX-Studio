//! The open venue: open, new, edit, save, changed mark and selection (data-model.md "Session").

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use venue::{
    Fixture, Id, Orientation, Point2, Point3, Problem, RawAddress, Room, Size, Venue, VenueParts,
};

/// The venue of one running app and what the operator did with it.
#[derive(Debug, Default)]
pub(crate) struct Session {
    open: Option<Open>,
    selection: Vec<Id>,
    field_errors: BTreeMap<String, String>,
    notices: Vec<String>,
}

/// A venue that is open. The venue's parts are the edit copy: every edit rebuilds the venue
/// from them.
#[derive(Debug)]
struct Open {
    folder: Option<PathBuf>,
    venue: Venue,
    load_problems: Vec<Problem>,
    changed: bool,
}

impl Session {
    /// The open venue, if any.
    pub(crate) fn venue(&self) -> Option<&Venue> {
        self.open.as_ref().map(|o| &o.venue)
    }

    /// The folder of the open venue; `None` for a new venue that was never saved.
    pub(crate) fn folder(&self) -> Option<&Path> {
        self.open.as_ref().and_then(|o| o.folder.as_deref())
    }

    /// True when the open venue has changes that are not saved.
    pub(crate) fn changed(&self) -> bool {
        self.open.as_ref().is_some_and(|o| o.changed)
    }

    /// Problems of the last load that a build does not give again (file problems).
    pub(crate) fn load_problems(&self) -> &[Problem] {
        self.open.as_ref().map_or(&[], |o| &o.load_problems)
    }

    /// Every problem of the open venue: the load problems, then the problems of the build.
    pub(crate) fn problems(&self) -> impl Iterator<Item = &Problem> {
        self.load_problems()
            .iter()
            .chain(self.venue().map_or(&[][..], Venue::problems))
    }

    /// The selected fixtures; the fixture properties edit the first.
    pub(crate) fn selection(&self) -> &[Id] {
        &self.selection
    }

    /// Replaces the selection; another first fixture drops the field errors of the earlier one.
    pub(crate) fn select(&mut self, fixtures: Vec<Id>) {
        if fixtures.first() != self.selection.first() {
            self.field_errors.clear();
        }
        self.selection = fixtures;
    }

    /// Adds a fixture (data-model.md "Fixture edits") and selects it; nothing happens without a
    /// venue or without a profile.
    pub(crate) fn add_fixture(&mut self) {
        let mut added = None;
        self.edit(|parts| added = add_fixture(parts));
        if let Some(id) = added {
            self.select(vec![id]);
        }
    }

    /// Removes the first selected fixture, also from every group.
    pub(crate) fn remove_selected(&mut self) {
        let Some(gone) = self.selection.first().cloned() else {
            return;
        };
        self.edit(|parts| {
            parts.fixtures.retain(|f| f.id != gone);
            for group in &mut parts.groups {
                group.fixtures.retain(|m| *m != gone);
            }
        });
        self.select(Vec::new());
    }

    /// The text of a typed value that does not parse, by field.
    pub(crate) fn field_error(&self, field: &str) -> Option<&str> {
        self.field_errors.get(field).map(String::as_str)
    }

    /// Sets or clears the error of a field; the venue keeps the last value that parsed.
    pub(crate) fn set_field_error(&mut self, field: &str, error: Option<String>) {
        match error {
            Some(text) => self.field_errors.insert(field.to_owned(), text),
            None => self.field_errors.remove(field),
        };
    }

    /// The one-time messages since the last call.
    pub(crate) fn take_notices(&mut self) -> Vec<String> {
        std::mem::take(&mut self.notices)
    }

    /// Opens the venue folder. A refused folder keeps the earlier venue and gives a notice with
    /// the folder and the reason; the result says whether the folder opened.
    pub(crate) fn open(&mut self, folder: &Path) -> bool {
        match venue::load(folder) {
            Ok(loaded) => {
                self.open = Some(opened(loaded, folder));
                self.forget_edits();
                true
            }
            Err(refused) => {
                self.notices.push(format!(
                    "The venue in {} does not open: {refused}.",
                    folder.display()
                ));
                false
            }
        }
    }

    /// Starts a new venue with an 8 m × 6 m × 3 m room, a rectangular floor and no zones.
    pub(crate) fn new_venue(&mut self, id: Id, name: String) {
        let room = Room {
            name: name.clone(),
            size: Size {
                width: 8.0,
                depth: 6.0,
                height: 3.0,
            },
            floor: [(0.0, 0.0), (8.0, 0.0), (8.0, 6.0), (0.0, 6.0)]
                .map(|(x, y)| Point2 { x, y })
                .to_vec(),
        };
        let parts = VenueParts {
            id,
            name,
            profiles: Vec::new(),
            fixtures: Vec::new(),
            groups: Vec::new(),
            room: Some(room),
            zones: Some(Vec::new()),
            safety: venue::SafetySettings::default(),
        };
        self.open = Some(Open {
            folder: None,
            venue: Venue::build(parts),
            load_problems: Vec::new(),
            changed: true,
        });
        self.forget_edits();
    }

    /// Changes the open venue and checks it again; nothing happens without a venue.
    pub(crate) fn edit(&mut self, change: impl FnOnce(&mut VenueParts)) {
        let Some(open) = &mut self.open else {
            return;
        };
        let mut parts = open.venue.parts().clone();
        change(&mut parts);
        open.venue = Venue::build(parts);
        open.changed = true;
    }

    /// Saves the open venue into `folder`, then loads it again so the problems match the disk.
    /// A failed save keeps the changes and gives a notice with the step and the folder; a new
    /// backup of the earlier copy gives a notice with its path. The result says whether it saved.
    pub(crate) fn save_to(&mut self, folder: &Path) -> bool {
        let Some(open) = &mut self.open else {
            return false;
        };
        let before = backups_of(folder);
        if let Err(error) = venue::save(&open.venue, folder) {
            self.notices.push(format!(
                "The venue is not saved in {}: {error}.",
                folder.display()
            ));
            return false;
        }
        for backup in backups_of(folder).difference(&before) {
            self.notices.push(format!(
                "The earlier copy held a file that changed outside the studio or does not read; it is kept as {}.",
                backup.display()
            ));
        }
        match venue::load(folder) {
            Ok(loaded) => *open = opened(loaded, folder),
            Err(refused) => {
                self.notices.push(format!(
                    "The venue is saved in {}, but it does not open again: {refused}.",
                    folder.display()
                ));
                open.folder = Some(folder.to_owned());
                open.changed = false;
            }
        }
        true
    }

    fn forget_edits(&mut self) {
        self.selection.clear();
        self.field_errors.clear();
    }
}

/// Adds a fixture: identifier `fixture-<n>` with the first free `n`, the first profile, the
/// first free address after the last fixture, at the room centre on the floor. `None` when the
/// venue has no profile.
fn add_fixture(parts: &mut VenueParts) -> Option<Id> {
    let profile = parts.profiles.first()?;
    let count = |profile: &Id| {
        parts
            .profiles
            .iter()
            .find(|p| p.id == *profile)
            .map_or(1, |p| u32::from(p.channel_count.max(1)))
    };
    let taken: BTreeSet<&str> = parts.fixtures.iter().map(|f| f.id.as_str()).collect();
    let id = (1u32..)
        .map(|n| format!("fixture-{n}"))
        .find(|text| !taken.contains(text.as_str()))
        .and_then(|text| Id::new(&text).ok())?;
    // The channel after the fixture that ends last.
    let (mut universe, mut channel) = parts
        .fixtures
        .iter()
        .map(|f| {
            (
                u32::from(f.address.universe),
                u32::from(f.address.channel) + count(&f.profile),
            )
        })
        .max()
        .unwrap_or((1, 1));
    let needed = u32::from(profile.channel_count.max(1));
    if channel + needed - 1 > 512 {
        universe += 1;
        channel = 1;
    }
    let centre = parts.room.as_ref().map_or((0.0, 0.0), |room| {
        let (xs, ys): (Vec<f64>, Vec<f64>) = room.floor.iter().map(|p| (p.x, p.y)).unzip();
        let middle = |v: &[f64]| {
            let low = v.iter().copied().fold(f64::INFINITY, f64::min);
            let high = v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            if low.is_finite() && high.is_finite() {
                (low + high) / 2.0
            } else {
                0.0
            }
        };
        (middle(&xs), middle(&ys))
    });
    let number = parts.fixtures.len() + 1;
    parts.fixtures.push(Fixture {
        id: id.clone(),
        name: format!("Fixture {number}"),
        profile: profile.id.clone(),
        address: RawAddress {
            universe: u16::try_from(universe).unwrap_or(u16::MAX),
            channel: u16::try_from(channel).unwrap_or(u16::MAX),
        },
        position: Point3 {
            x: centre.0,
            y: centre.1,
            z: 0.0,
        },
        orientation: Orientation {
            yaw_deg: 0.0,
            pitch_deg: 0.0,
            roll_deg: 0.0,
        },
        invert_pan: false,
        invert_tilt: false,
        pan_offset_deg: 0.0,
        tilt_offset_deg: 0.0,
        limits: Vec::new(),
        default_wait_ms: venue::DEFAULT_WAIT_MS,
        zone_protection: true,
    });
    Some(id)
}

/// A loaded venue as an open one. A build of the loaded parts gives every problem except the
/// problems found in the files; those stay as load problems until the next save.
fn opened(loaded: Venue, folder: &Path) -> Open {
    let venue = Venue::build(loaded.parts().clone());
    let same =
        |a: &Problem, b: &Problem| a.level == b.level && a.item == b.item && a.reason == b.reason;
    let load_problems = loaded
        .problems()
        .iter()
        .filter(|p| !venue.problems().iter().any(|q| same(p, q)))
        .cloned()
        .collect();
    Open {
        folder: Some(folder.to_owned()),
        venue,
        load_problems,
        changed: false,
    }
}

/// The `<name>.backup-<seconds>` siblings of a venue folder.
fn backups_of(folder: &Path) -> BTreeSet<PathBuf> {
    let (Some(parent), Some(name)) = (folder.parent(), folder.file_name()) else {
        return BTreeSet::new();
    };
    let prefix = format!("{}.backup-", name.to_string_lossy());
    std::fs::read_dir(parent)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(&prefix))
        .map(|e| e.path())
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use venue::Item;

    use super::*;

    fn id(text: &str) -> Id {
        Id::new(text).unwrap()
    }

    fn fixture(name: &str, profile: &str) -> Fixture {
        Fixture {
            id: id(name),
            name: name.into(),
            profile: id(profile),
            address: RawAddress {
                universe: 1,
                channel: 1,
            },
            position: Point3 {
                x: 1.0,
                y: 1.0,
                z: 2.5,
            },
            orientation: Orientation {
                yaw_deg: 0.0,
                pitch_deg: 0.0,
                roll_deg: 0.0,
            },
            invert_pan: false,
            invert_tilt: false,
            pan_offset_deg: 0.0,
            tilt_offset_deg: 0.0,
            limits: Vec::new(),
            default_wait_ms: venue::DEFAULT_WAIT_MS,
            zone_protection: true,
        }
    }

    /// A session with a new venue saved into `<dir>/papa-kamer`.
    fn saved(dir: &Path) -> (Session, PathBuf) {
        let folder = dir.join("papa-kamer");
        let mut session = Session::default();
        session.new_venue(id("papa-kamer"), "Papa kamer".into());
        assert!(session.save_to(&folder), "{:?}", session.take_notices());
        session.take_notices();
        (session, folder)
    }

    /// A session with a copy of the saved test venue open.
    fn test_venue_session() -> (tempfile::TempDir, Session) {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../venue/tests/data/saved-on-linux/papa-kamer");
        let temp = tempfile::tempdir().unwrap();
        let mut session = Session::default();
        let venue = venue::load(&source).unwrap();
        let folder = temp.path().join("papa-kamer");
        venue::save(&venue, &folder).unwrap();
        assert!(session.open(&folder));
        (temp, session)
    }

    fn backups(dir: &Path) -> usize {
        fs::read_dir(dir)
            .unwrap()
            .filter(|e| {
                e.as_ref()
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .contains(".backup-")
            })
            .count()
    }

    #[test]
    fn new_venue_has_the_default_room_and_no_zones() {
        let mut session = Session::default();
        session.new_venue(id("zaal"), "Zaal".into());
        let parts = session.venue().unwrap().parts();
        assert_eq!(parts.id, id("zaal"));
        assert_eq!(parts.name, "Zaal");
        let room = parts.room.as_ref().unwrap();
        assert_eq!(
            room.size,
            Size {
                width: 8.0,
                depth: 6.0,
                height: 3.0
            }
        );
        assert_eq!(room.floor.len(), 4);
        assert!(room.check().is_empty());
        assert_eq!(parts.zones, Some(Vec::new()));
        assert!(parts.profiles.is_empty() && parts.fixtures.is_empty());
        assert!(parts.groups.is_empty());
        assert!(session.changed());
        assert_eq!(session.folder(), None);
        assert_eq!(session.problems().count(), 0);
    }

    #[test]
    fn added_fixture_takes_the_next_free_address_and_id() {
        let (_temp, mut session) = test_venue_session();
        session.add_fixture();
        let parts = session.venue().unwrap().parts();
        let added = parts
            .fixtures
            .iter()
            .find(|f| f.id == id("fixture-1"))
            .unwrap();
        let last_end = parts
            .fixtures
            .iter()
            .filter(|f| f.id != added.id)
            .map(|f| {
                let count = parts.profiles.iter().find(|p| p.id == f.profile).unwrap();
                f.address.channel + count.channel_count
            })
            .max()
            .unwrap();
        assert_eq!(added.address.universe, 1);
        assert_eq!(added.address.channel, last_end);
        assert_eq!(added.profile, parts.profiles[0].id);
        assert_eq!(session.selection(), [id("fixture-1")]);
        assert!(session.venue().unwrap().has_output(&added.id));

        session.add_fixture();
        assert_eq!(session.selection(), [id("fixture-2")]);
    }

    #[test]
    fn removed_fixture_leaves_every_group() {
        let (_temp, mut session) = test_venue_session();
        let gone = session.venue().unwrap().parts().fixtures[0].id.clone();
        session.select(vec![gone.clone()]);
        session.remove_selected();
        let parts = session.venue().unwrap().parts();
        assert!(parts.fixtures.iter().all(|f| f.id != gone));
        assert!(parts.groups.iter().all(|g| !g.fixtures.contains(&gone)));
        assert!(session.selection().is_empty());
        assert!(session.changed());
    }

    #[test]
    fn no_profile_adds_no_fixture() {
        let mut session = Session::default();
        session.new_venue(id("zaal"), "Zaal".into());
        session.add_fixture();
        assert!(session.venue().unwrap().parts().fixtures.is_empty());
    }

    #[test]
    fn open_sets_the_venue_and_clears_changed() {
        let dir = tempfile::tempdir().unwrap();
        let (mut session, folder) = saved(dir.path());
        session.edit(|p| p.name = "Changed".into());
        session.selection = vec![id("fixture-1")];
        assert!(session.changed());

        assert!(session.open(&folder));
        assert_eq!(session.venue().unwrap().parts().name, "Papa kamer");
        assert_eq!(session.folder(), Some(folder.as_path()));
        assert!(!session.changed());
        assert!(session.selection().is_empty());
        assert!(session.take_notices().is_empty());
    }

    #[test]
    fn refused_open_keeps_the_earlier_venue() {
        let dir = tempfile::tempdir().unwrap();
        let (mut session, folder) = saved(dir.path());
        session.edit(|p| p.name = "Changed".into());
        let empty = dir.path().join("empty");
        fs::create_dir(&empty).unwrap();

        assert!(!session.open(&empty));
        assert_eq!(session.venue().unwrap().parts().name, "Changed");
        assert_eq!(session.folder(), Some(folder.as_path()));
        assert!(session.changed());
        let notices = session.take_notices();
        assert_eq!(notices.len(), 1, "{notices:?}");
        assert!(notices[0].contains(&empty.display().to_string()));
        assert!(notices[0].contains("venue.json"), "{}", notices[0]);
    }

    #[test]
    fn every_edit_rebuilds_the_venue_and_sets_changed() {
        let dir = tempfile::tempdir().unwrap();
        let (mut session, _) = saved(dir.path());
        assert!(!session.changed());

        session.edit(|p| p.fixtures.push(fixture("fixture-1", "par")));
        let venue = session.venue().unwrap();
        assert!(session.changed());
        assert_eq!(venue.parts().fixtures.len(), 1);
        assert!(!venue.has_output(&id("fixture-1")));
        assert!(
            venue
                .problems()
                .iter()
                .any(|p| p.item == Item::Fixture(id("fixture-1")) && p.is_error())
        );

        session.edit(|p| p.fixtures.clear());
        assert_eq!(session.problems().count(), 0);
        assert!(session.changed());
    }

    #[test]
    fn edit_without_a_venue_changes_nothing() {
        let mut session = Session::default();
        session.edit(|p| p.name = "Changed".into());
        assert!(session.venue().is_none());
        assert!(!session.changed());
    }

    #[test]
    fn load_problems_stay_after_an_edit() {
        let dir = tempfile::tempdir().unwrap();
        let (mut session, folder) = saved(dir.path());
        fs::write(folder.join("fixtures.json"), b"not json").unwrap();

        assert!(session.open(&folder));
        let file_problem = |s: &Session| {
            s.problems()
                .any(|p| p.item == Item::File("fixtures.json".into()))
        };
        assert!(!session.load_problems().is_empty());
        assert!(file_problem(&session));

        session.edit(|p| p.name = "Changed".into());
        assert!(file_problem(&session));
        assert!(session.changed());
    }

    #[test]
    fn save_reloads_and_clears_changed() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("zaal");
        let mut session = Session::default();
        session.new_venue(id("zaal"), "Zaal".into());
        session.edit(|p| p.name = "Grote zaal".into());

        assert!(session.save_to(&folder));
        assert!(!session.changed());
        assert_eq!(session.folder(), Some(folder.as_path()));
        assert_eq!(
            session.venue().unwrap(),
            &venue::load(&folder).unwrap(),
            "the session holds what the disk holds"
        );
        assert!(session.take_notices().is_empty());
    }

    #[test]
    fn save_after_a_damaged_file_clears_load_problems_and_names_the_backup() {
        let dir = tempfile::tempdir().unwrap();
        let (mut session, folder) = saved(dir.path());
        fs::write(folder.join("fixtures.json"), b"not json").unwrap();
        assert!(session.open(&folder));
        assert_eq!(backups(dir.path()), 0);

        assert!(session.save_to(&folder));
        assert!(session.load_problems().is_empty());
        assert_eq!(backups(dir.path()), 1);
        let notices = session.take_notices();
        assert_eq!(notices.len(), 1, "{notices:?}");
        assert!(notices[0].contains("papa-kamer.backup-"), "{}", notices[0]);
    }

    #[test]
    fn failed_save_keeps_changed_and_names_the_step_and_folder() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a-file");
        fs::write(&file, b"").unwrap();
        let target = file.join("zaal");
        let mut session = Session::default();
        session.new_venue(id("zaal"), "Zaal".into());

        assert!(!session.save_to(&target));
        assert!(session.changed());
        assert_eq!(session.folder(), None);
        let notices = session.take_notices();
        assert_eq!(notices.len(), 1, "{notices:?}");
        assert!(
            notices[0].contains(&target.display().to_string()),
            "{}",
            notices[0]
        );
        assert!(notices[0].contains("step '"), "{}", notices[0]);
    }
}
