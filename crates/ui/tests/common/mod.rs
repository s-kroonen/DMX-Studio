//! Helpers the UI tests share: a workspace in a headless harness, a fake folder dialog and a
//! copy of a saved test venue.

#![allow(dead_code)] // each test file uses part of the helpers

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use egui_kittest::Harness;
use ui::{Dialogs, FolderAnswer, FolderPurpose, Stored, StudioUi};

/// Folders the fake dialog returns, in order; `None` stands for a cancelled dialog. While held,
/// the dialog stays open, the way a system dialog stays open while the operator looks.
#[derive(Clone, Default)]
pub struct FakeDialogs {
    answers: Arc<Mutex<VecDeque<Option<PathBuf>>>>,
    open: Arc<Mutex<bool>>,
    held: Arc<Mutex<bool>>,
}

impl FakeDialogs {
    /// Queues the answer of the next folder dialog.
    pub fn answer(&self, folder: Option<&Path>) {
        if let Ok(mut answers) = self.answers.lock() {
            answers.push_back(folder.map(Path::to_path_buf));
        }
    }

    /// Keeps the dialog open until [`FakeDialogs::release`].
    pub fn hold(&self) {
        if let Ok(mut held) = self.held.lock() {
            *held = true;
        }
    }

    /// Lets the dialog give its answer.
    pub fn release(&self) {
        if let Ok(mut held) = self.held.lock() {
            *held = false;
        }
    }
}

impl Dialogs for FakeDialogs {
    fn ask_folder(&mut self, _purpose: FolderPurpose) {
        if let Ok(mut open) = self.open.lock() {
            *open = true;
        }
    }

    fn folder(&mut self) -> FolderAnswer {
        let open = self.open.lock().map(|o| *o).unwrap_or(false);
        let held = self.held.lock().map(|h| *h).unwrap_or(false);
        if !open {
            return FolderAnswer::Cancelled;
        }
        if held {
            return FolderAnswer::Waiting;
        }
        if let Ok(mut o) = self.open.lock() {
            *o = false;
        }
        match self
            .answers
            .lock()
            .ok()
            .and_then(|mut a| a.pop_front())
            .flatten()
        {
            Some(folder) => FolderAnswer::Picked(folder),
            None => FolderAnswer::Cancelled,
        }
    }
}

/// A workspace from `stored` in a harness of `size` points, with its fake dialogs.
pub fn harness(stored: Stored<'_>, size: [f32; 2]) -> (Harness<'static, StudioUi>, FakeDialogs) {
    scaled_harness(stored, size, 1.0)
}

/// [`harness`] on a display with `pixels_per_point` pixels per point (a scaled display).
pub fn scaled_harness(
    stored: Stored<'_>,
    size: [f32; 2],
    pixels_per_point: f32,
) -> (Harness<'static, StudioUi>, FakeDialogs) {
    let dialogs = FakeDialogs::default();
    let studio = StudioUi::new(stored, Box::new(dialogs.clone()));
    let harness = Harness::builder()
        .with_size(egui::vec2(size[0], size[1]))
        .with_pixels_per_point(pixels_per_point)
        .with_accessibility_check(false)
        .build_ui_state(|ui, studio: &mut StudioUi| studio.show(ui), studio);
    (harness, dialogs)
}

/// Runs the harness until the ui settles, then fails on any input widget without an accessible
/// name. egui_dock's dividers between docked panels have none and are left out: they are the
/// library's widgets, not this app's.
pub fn settle(harness: &mut Harness<'_, StudioUi>) {
    harness.run();
    let unnamed: Vec<String> = harness
        .unnamed_widgets()
        .into_iter()
        .filter(|widget| !widget.starts_with("Splitter "))
        .collect();
    assert!(
        unnamed.is_empty(),
        "widgets without a name:\n{}",
        unnamed.join("\n")
    );
}

/// A copy of the saved test venue in a new temporary folder; the folder goes when the returned
/// guard drops.
pub fn test_venue() -> (tempfile::TempDir, PathBuf) {
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../venue/tests/data/saved-on-linux/papa-kamer");
    let temp = tempfile::tempdir().unwrap();
    let target = temp.path().join("papa-kamer");
    copy_dir(&source, &target);
    (temp, target)
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        let target = to.join(entry.file_name());
        if path.is_dir() {
            copy_dir(&path, &target);
        } else {
            std::fs::copy(&path, &target).unwrap();
        }
    }
}

/// A copy of the test venue crowded with what makes panels spill: 40 fixtures with names far
/// wider than a screen, ids of 64 characters, four groups with long names that hold every
/// fixture, and addresses that overlap, so every fixture has a problem.
pub fn crowded_venue() -> (tempfile::TempDir, PathBuf) {
    let (temp, folder) = test_venue();
    let long = "on the upper truss far stage left behind the second curtain near rigging point";
    let fixtures: Vec<serde_json::Value> = (1..=40)
        .map(|n| {
            serde_json::json!({
                "id": format!("fx-crowded-{n:02}-{}", "x".repeat(49)),
                "name": format!("Fixture {n:02} {long} {long} {long} {n:02}"),
                "profile": "generic-rgbw-moving-head-14ch",
                "address": { "universe": 1, "channel": 1 + (n % 10) * 5 },
                "position": { "x": 1.0, "y": 1.0, "z": 1.0 },
                "orientation": { "yaw_deg": 0.0, "pitch_deg": 0.0, "roll_deg": 0.0 },
                "invert_pan": false,
                "invert_tilt": false,
                "pan_offset_deg": 0.0,
                "tilt_offset_deg": 0.0
            })
        })
        .collect();
    let ids: Vec<&serde_json::Value> = fixtures.iter().map(|f| &f["id"]).collect();
    let groups: Vec<serde_json::Value> = (1..=4)
        .map(|n| {
            serde_json::json!({
                "id": format!("group-{n}"),
                "name": format!("Group {n} of every fixture {long} {long}"),
                "color": "#ff0000",
                "fixtures": ids
            })
        })
        .collect();
    let write = |name: &str, value: &Vec<serde_json::Value>| {
        std::fs::write(folder.join(name), serde_json::to_vec_pretty(value).unwrap()).unwrap();
    };
    write("fixtures.json", &fixtures);
    write("groups.json", &groups);
    (temp, folder)
}
