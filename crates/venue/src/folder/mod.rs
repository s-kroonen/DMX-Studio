//! The venue folder on disk: a master file and one JSON file per kind of data (research R-1).

mod files;
mod load;
mod master;
pub(crate) mod save;

pub use load::load;
pub use master::MAX_FILES;
pub use save::save;

use std::path::Path;

/// Reads a file chosen for import, with the same size limit as venue files.
pub(crate) fn read_for_import(file: &Path) -> Result<Vec<u8>, Refused> {
    let name = file.display().to_string();
    files::read_limited(file).map_err(|e| match e {
        files::ReadError::Missing => Refused::Io {
            file: name,
            message: "file not found".into(),
        },
        files::ReadError::TooLarge => Refused::TooLarge {
            file: name,
            limit: MAX_FILE_BYTES,
        },
        files::ReadError::Io(message) => Refused::Io {
            file: name,
            message,
        },
    })
}

/// The format version this build writes and reads.
pub const FORMAT_VERSION: u32 = 1;

/// The largest file a venue folder may hold, in bytes (16 MiB, research R-3).
pub const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;

/// Why a venue folder cannot be loaded at all. Every other fault loads, with problems.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    /// The folder has no `venue.json`.
    #[error("{folder} has no venue.json")]
    NoMasterFile {
        /// The folder.
        folder: String,
    },
    /// `venue.json` cannot be read as a master file.
    #[error("venue.json cannot be read: {reason}")]
    MasterFile {
        /// Why.
        reason: String,
    },
    /// The folder was written by a newer version of the app.
    #[error("format version {found} is newer than version {known}, the newest this app reads")]
    NewerVersion {
        /// Version in the file.
        found: u64,
        /// Newest version this build knows.
        known: u32,
    },
    /// `venue.json` names a path outside the venue folder.
    #[error("venue.json names '{path}', which is not a file inside the venue folder")]
    PathOutsideFolder {
        /// The path as written.
        path: String,
    },
    /// The file is larger than [`MAX_FILE_BYTES`].
    #[error("{file} has more than {limit} bytes")]
    TooLarge {
        /// The file.
        file: String,
        /// The limit.
        limit: u64,
    },
    /// The file is not a venue file of the previous version.
    #[error("{file} is not a version 1 venue file: {reason}")]
    NotAVenueFile {
        /// The file.
        file: String,
        /// Why.
        reason: String,
    },
    /// The file system refused a read or a rename.
    #[error("{file}: {message}")]
    Io {
        /// The file or folder.
        file: String,
        /// The system's message.
        message: String,
    },
}

/// Why a save failed. The previous save stays as it was.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("save failed at step '{step}' on {path}: {message}")]
pub struct SaveError {
    /// The step: check, prepare, write, flush, swap or clean up.
    pub step: &'static str,
    /// The file or folder.
    pub path: String,
    /// The system's message.
    pub message: String,
}
