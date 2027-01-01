//! The secret of one start and its file (FR-027). The bytes appear in no `Debug` text, no error
//! and no message.

use std::ffi::OsString;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// The file in the secret folder.
pub const FILE_NAME: &str = "link.secret";

/// The file a new secret is written to before it moves into place.
const NEW_FILE_NAME: &str = "link.secret.new";

/// Why there is no secret.
#[derive(Debug, thiserror::Error)]
pub enum SecretError {
    /// The variable that names the user's private folder is not set or not absolute.
    #[error("{0} is not set to an absolute path: no private folder for the secret")]
    NoFolder(&'static str),
    /// Others can reach the path.
    #[error("{} is open to others (mode {mode:o}): remove it or narrow its permissions", path.display())]
    TooWide {
        /// The folder or file.
        path: PathBuf,
        /// Its permission bits.
        mode: u32,
    },
    /// The path belongs to another user, or is not a plain folder or file.
    #[error("{} is not a plain folder or file of this user", .0.display())]
    NotOurs(PathBuf),
    /// The file does not hold 32 bytes.
    #[error("{} does not hold a secret", .0.display())]
    Broken(PathBuf),
    /// The system gave no random bytes.
    #[error("the system gives no random bytes")]
    Random,
    /// The folder or file could not be written or read.
    #[error("{}: {source}", path.display())]
    Io {
        /// The folder or file.
        path: PathBuf,
        /// Why.
        source: io::Error,
    },
}

/// The secret folder below the user's private folder: `$XDG_RUNTIME_DIR/dmx-studio`, and on
/// Windows `%LOCALAPPDATA%\DMX-Studio`. `lookup` reads a variable, `std::env::var_os` outside
/// tests.
pub fn secret_folder(
    lookup: impl Fn(&'static str) -> Option<OsString>,
) -> Result<PathBuf, SecretError> {
    let (variable, name) = if cfg!(windows) {
        ("LOCALAPPDATA", "DMX-Studio")
    } else {
        ("XDG_RUNTIME_DIR", "dmx-studio")
    };
    lookup(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .map(|path| path.join(name))
        .ok_or(SecretError::NoFolder(variable))
}

/// 32 random bytes that the output process makes at every start.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret([u8; 32]);

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(..)")
    }
}

impl Secret {
    /// A new secret in memory.
    pub fn random() -> Result<Self, SecretError> {
        let mut bytes = [0; 32];
        getrandom::fill(&mut bytes).map_err(|_| SecretError::Random)?;
        Ok(Self(bytes))
    }

    /// A new secret, written to `folder`: into a new file that then replaces the old one, so a
    /// reader never sees half a secret. On Linux the folder has mode 0700 and the file 0600; a
    /// folder or an earlier file that is wider or of another user stops the start.
    pub fn create(folder: &Path) -> Result<Self, SecretError> {
        make_folder(folder)?;
        let new = folder.join(NEW_FILE_NAME);
        let place = folder.join(FILE_NAME);
        // Left over from a start that was cut short.
        match fs::remove_file(&new) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                return Err(io_error(&new)(error));
            }
            _ => {}
        }
        let secret = Self::random()?;
        let mut file = private_file(&new)?;
        check_private(folder, &file, true)?;
        if fs::symlink_metadata(&place).is_ok() {
            check_private(&place, &file, false)?;
        }
        file.write_all(&secret.0).map_err(io_error(&new))?;
        drop(file);
        fs::rename(&new, &place).map_err(io_error(&place))?;
        Ok(secret)
    }

    /// The secret of the running output process, from `folder`.
    pub fn load(folder: &Path) -> Result<Self, SecretError> {
        let place = folder.join(FILE_NAME);
        let file = File::open(&place).map_err(io_error(&place))?;
        // One byte more than a secret, so a longer file shows.
        let mut bytes = Vec::with_capacity(33);
        file.take(33)
            .read_to_end(&mut bytes)
            .map_err(io_error(&place))?;
        let bytes = bytes.try_into().map_err(|_| SecretError::Broken(place))?;
        Ok(Self(bytes))
    }

    pub(crate) fn bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

fn io_error(path: &Path) -> impl Fn(io::Error) -> SecretError {
    let path = path.to_owned();
    move |source| SecretError::Io {
        path: path.clone(),
        source,
    }
}

fn make_folder(folder: &Path) -> Result<(), SecretError> {
    match private_folder().create(folder) {
        Err(error) if error.kind() != io::ErrorKind::AlreadyExists => Err(io_error(folder)(error)),
        _ => Ok(()),
    }
}

#[cfg(unix)]
fn private_folder() -> fs::DirBuilder {
    let mut builder = fs::DirBuilder::new();
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder
}

#[cfg(not(unix))]
fn private_folder() -> fs::DirBuilder {
    fs::DirBuilder::new()
}

fn private_file(path: &Path) -> Result<File, SecretError> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path).map_err(io_error(path))
}

/// Refuses a folder or file that others can reach or that another user owns. `made` is a file
/// this process made, so its owner is this user.
#[cfg(unix)]
fn check_private(path: &Path, made: &File, folder: bool) -> Result<(), SecretError> {
    use std::os::unix::fs::MetadataExt;
    let found = fs::symlink_metadata(path).map_err(io_error(path))?;
    let user = made.metadata().map_err(io_error(path))?.uid();
    let plain = if folder {
        found.is_dir()
    } else {
        found.is_file()
    };
    if !plain || found.uid() != user {
        return Err(SecretError::NotOurs(path.to_owned()));
    }
    let mode = found.mode() & 0o777;
    if mode & 0o077 != 0 {
        return Err(SecretError::TooWide {
            path: path.to_owned(),
            mode,
        });
    }
    Ok(())
}

/// Windows: the default access of `%LOCALAPPDATA%` (user, SYSTEM, administrators) stands; checking
/// an access list needs `unsafe` code (accepted risk, FR-027).
#[cfg(not(unix))]
fn check_private(_path: &Path, _made: &File, _folder: bool) -> Result<(), SecretError> {
    Ok(())
}
