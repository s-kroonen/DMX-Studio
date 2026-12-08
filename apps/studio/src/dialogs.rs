//! The system folder dialog through rfd (research R-6).

use std::path::PathBuf;

use ui::{Dialogs, FolderPurpose};

/// The dialogs of the operating system.
pub struct SystemDialogs;

impl Dialogs for SystemDialogs {
    fn pick_folder(&mut self, purpose: FolderPurpose) -> Option<PathBuf> {
        let title = match purpose {
            FolderPurpose::Open => "Open a venue folder",
            FolderPurpose::SaveAs => "Save the venue into a folder",
        };
        rfd::FileDialog::new().set_title(title).pick_folder()
    }
}
