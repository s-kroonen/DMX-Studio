//! The secret of one start: new every time, for this user only, and in no text (FR-027).

#![cfg(test)]

mod common;

use std::ffi::OsString;
use std::fs;

use common::*;
use link::{FILE_NAME, Secret, SecretError, secret_folder};

#[test]
fn every_start_makes_a_new_secret_and_replaces_the_file_whole() {
    let folder = new_folder("secret");
    let first = Secret::create(&folder).unwrap();
    assert_eq!(Secret::load(&folder).unwrap(), first);
    let second = Secret::create(&folder).unwrap();
    assert_ne!(first, second);
    assert_eq!(Secret::load(&folder).unwrap(), second);
    assert_eq!(fs::read(folder.join(FILE_NAME)).unwrap().len(), 32);
    let files: Vec<_> = fs::read_dir(&folder).unwrap().collect();
    assert_eq!(files.len(), 1, "no half file stays: {files:?}");
    // A start that was cut short left a file behind.
    fs::write(folder.join("link.secret.new"), b"half").unwrap();
    let third = Secret::create(&folder).unwrap();
    assert_eq!(Secret::load(&folder).unwrap(), third);
}

#[test]
fn a_file_of_another_length_is_no_secret() {
    let folder = new_folder("length");
    Secret::create(&folder).unwrap();
    for length in [0, 31, 33, 5_000] {
        fs::write(folder.join(FILE_NAME), vec![1; length]).unwrap();
        let result = Secret::load(&folder);
        assert!(matches!(result, Err(SecretError::Broken(_))), "{result:?}");
    }
}

#[test]
fn safety_link_secret_appears_in_no_text() {
    let folder = new_folder("text");
    let secret = Secret::create(&folder).unwrap();
    let bytes = fs::read(folder.join(FILE_NAME)).unwrap();
    assert_eq!(format!("{secret:?}"), "Secret(..)");
    fs::write(folder.join(FILE_NAME), &bytes[..31]).unwrap();
    let error = Secret::load(&folder).unwrap_err();
    let list = format!("{:?}", &bytes[..4]);
    let list = list.trim_matches(['[', ']']);
    for text in [error.to_string(), format!("{error:?}")] {
        assert!(!text.contains(list), "{text}");
    }
}

#[cfg(unix)]
mod unix {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::Path;

    fn set(path: &Path, mode: u32) {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    }

    fn mode(path: &Path) -> u32 {
        fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    #[test]
    fn safety_link_secret_folder_and_file_are_for_the_user_only() {
        let folder = new_folder("modes");
        Secret::create(&folder).unwrap();
        assert_eq!(mode(&folder), 0o700);
        assert_eq!(mode(&folder.join(FILE_NAME)), 0o600);
    }

    #[test]
    fn safety_link_secret_folder_wider_than_0700_refuses_start() {
        for wide in [0o710, 0o701, 0o755, 0o777] {
            let folder = new_folder("wide-folder");
            fs::create_dir(&folder).unwrap();
            set(&folder, wide);
            let error = Secret::create(&folder).unwrap_err();
            assert!(matches!(error, SecretError::TooWide { .. }), "{error:?}");
            assert!(
                error.to_string().contains(folder.to_str().unwrap()),
                "{error}"
            );
            assert!(!folder.join(FILE_NAME).exists());
        }
    }

    #[test]
    fn safety_link_secret_file_wider_than_0600_refuses_start() {
        let folder = new_folder("wide-file");
        Secret::create(&folder).unwrap();
        let file = folder.join(FILE_NAME);
        let before = fs::read(&file).unwrap();
        for wide in [0o640, 0o604, 0o666] {
            set(&file, wide);
            let error = Secret::create(&folder).unwrap_err();
            assert!(matches!(error, SecretError::TooWide { .. }), "{error:?}");
            assert_eq!(fs::read(&file).unwrap(), before);
        }
    }

    #[test]
    fn safety_link_secret_folder_that_is_a_link_refuses_start() {
        let real = new_folder("real");
        fs::create_dir(&real).unwrap();
        set(&real, 0o700);
        let folder = new_folder("link");
        symlink(&real, &folder).unwrap();
        let error = Secret::create(&folder).unwrap_err();
        assert!(matches!(error, SecretError::NotOurs(_)), "{error:?}");
    }

    #[test]
    fn safety_link_secret_without_xdg_runtime_dir_refuses_start() {
        for value in [None, Some("")] {
            let error = secret_folder(|name| {
                assert_eq!(name, "XDG_RUNTIME_DIR");
                value.map(OsString::from)
            })
            .unwrap_err();
            assert!(error.to_string().contains("XDG_RUNTIME_DIR"), "{error}");
        }
        let folder = secret_folder(|_| Some("/run/user/1000".into())).unwrap();
        assert_eq!(folder, Path::new("/run/user/1000/dmx-studio"));
    }
}

#[cfg(windows)]
#[test]
fn the_folder_is_in_local_app_data() {
    assert!(secret_folder(|_| None::<OsString>).is_err());
    let folder = secret_folder(|_| Some(r"C:\Users\x\AppData\Local".into())).unwrap();
    assert!(folder.ends_with("DMX-Studio"));
}
