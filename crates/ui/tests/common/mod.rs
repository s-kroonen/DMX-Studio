//! Helpers the UI tests share: a workspace in a headless harness, a fake folder dialog and a
//! copy of a saved test venue.

#![allow(dead_code)] // each test file uses part of the helpers

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use egui_kittest::Harness;
use ui::{Dialogs, FolderPurpose, Stored, StudioUi};

/// Folders the fake dialog returns, in order; `None` stands for a cancelled dialog.
#[derive(Clone, Default)]
pub struct FakeDialogs {
    answers: Arc<Mutex<VecDeque<Option<PathBuf>>>>,
}

impl FakeDialogs {
    /// Queues the answer of the next folder dialog.
    pub fn answer(&self, folder: Option<&Path>) {
        if let Ok(mut answers) = self.answers.lock() {
            answers.push_back(folder.map(Path::to_path_buf));
        }
    }
}

impl Dialogs for FakeDialogs {
    fn pick_folder(&mut self, _purpose: FolderPurpose) -> Option<PathBuf> {
        self.answers.lock().ok()?.pop_front().flatten()
    }
}

/// A workspace from `stored` in a harness of `size` points, with its fake dialogs.
pub fn harness(stored: Stored<'_>, size: [f32; 2]) -> (Harness<'static, StudioUi>, FakeDialogs) {
    let dialogs = FakeDialogs::default();
    let studio = StudioUi::new(stored, Box::new(dialogs.clone()));
    let harness = Harness::builder()
        .with_size(egui::vec2(size[0], size[1]))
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
