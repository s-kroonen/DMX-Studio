//! One app at a time: `studio.lock` and `studio.wake` in the settings folder (FR-019, R-5).
//!
//! The first start holds a lock on `studio.lock`; the system frees it when the process ends, also
//! after a crash. A second start finds the lock held, writes a time stamp into `studio.wake` and
//! ends. The first app reads `studio.wake` four times a second and comes to the front when the
//! time stamp changes.

use std::fs::{File, OpenOptions};
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The lock file in the settings folder.
const LOCK_FILE: &str = "studio.lock";
/// The file a second start writes its time stamp into.
const WAKE_FILE: &str = "studio.wake";
/// How often the first app reads `studio.wake`.
const WATCH_EVERY: Duration = Duration::from_millis(250);
/// The most bytes of `studio.wake` the watcher reads; a time stamp is about 20.
const WAKE_LIMIT: u64 = 64;

/// The result of a start's claim on the settings folder.
pub enum Claim {
    /// This start is the only app; it holds the lock while the value lives.
    First(Instance),
    /// Another app holds the lock; `studio.wake` has a new time stamp.
    Running,
}

/// The lock of the running app and the watcher of `studio.wake`.
pub struct Instance {
    _lock: File,
    wake: PathBuf,
}

/// Claims the settings folder for this start.
pub fn claim(folder: &Path) -> io::Result<Claim> {
    let lock = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(folder.join(LOCK_FILE))?;
    let wake = folder.join(WAKE_FILE);
    match lock.try_lock() {
        Ok(()) => Ok(Claim::First(Instance { _lock: lock, wake })),
        Err(std::fs::TryLockError::WouldBlock) => {
            std::fs::write(&wake, time_stamp())?;
            Ok(Claim::Running)
        }
        Err(std::fs::TryLockError::Error(error)) => Err(error),
    }
}

/// Nanoseconds since 1970 and the process id: two starts never write the same text.
fn time_stamp() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    format!("{nanos} {}", std::process::id())
}

/// The first `WAKE_LIMIT` bytes of `studio.wake`; `None` when it is missing or does not read.
fn read_wake(path: &Path) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(WAKE_LIMIT)
        .read_to_end(&mut bytes)
        .ok()?;
    Some(bytes)
}

/// Reads `studio.wake` and says when its time stamp changes.
pub struct Wake {
    path: PathBuf,
    last: Option<Vec<u8>>,
}

impl Wake {
    /// True when `studio.wake` holds another time stamp than at the last call.
    pub fn changed(&mut self) -> bool {
        let now = read_wake(&self.path);
        if now.is_some() && now != self.last {
            self.last = now;
            true
        } else {
            false
        }
    }
}

impl Instance {
    /// A watcher that starts from the present content of `studio.wake`.
    pub fn wake(&self) -> Wake {
        Wake {
            last: read_wake(&self.wake),
            path: self.wake.clone(),
        }
    }

    /// Calls `on_wake` from a thread of its own each time a second start writes `studio.wake`.
    /// The thread runs until the process ends.
    pub fn watch(&self, on_wake: impl Fn() + Send + 'static) {
        let mut wake = self.wake();
        let started = std::thread::Builder::new()
            .name("wake watcher".into())
            .spawn(move || {
                loop {
                    std::thread::sleep(WATCH_EVERY);
                    if wake.changed() {
                        on_wake();
                    }
                }
            });
        if let Err(error) = started {
            eprintln!("DMX Studio: a second start cannot bring this window to the front: {error}");
        }
    }
}

/// Brings the main window to the front after a second start. Windows and X11 take `Focus`.
/// Wayland lets no app raise its own window, and winit 0.30 ignores `Focus` there; the attention
/// request activates the window with a token of its own, and GNOME shows "DMX Studio is ready"
/// instead (R-5).
pub fn bring_forward(context: &eframe::egui::Context) {
    context.send_viewport_cmd(eframe::egui::ViewportCommand::Focus);
    context.send_viewport_cmd(eframe::egui::ViewportCommand::RequestUserAttention(
        eframe::egui::UserAttentionType::Informational,
    ));
    context.request_repaint();
}

#[cfg(test)]
mod tests {
    use super::{Claim, claim};

    fn first(folder: &std::path::Path) -> super::Instance {
        match claim(folder).unwrap() {
            Claim::First(instance) => instance,
            Claim::Running => panic!("the first claim found the folder held"),
        }
    }

    #[test]
    fn second_claim_finds_the_first_and_wakes_it() {
        let folder = tempfile::tempdir().unwrap();
        let instance = first(folder.path());
        let mut wake = instance.wake();
        assert!(!wake.changed(), "no second start yet");

        assert!(matches!(claim(folder.path()).unwrap(), Claim::Running));
        assert!(folder.path().join("studio.wake").exists());
        assert!(wake.changed(), "the first app sees the second start");
        assert!(!wake.changed(), "once per start");

        assert!(matches!(claim(folder.path()).unwrap(), Claim::Running));
        assert!(wake.changed(), "and the next one");
    }

    #[test]
    fn claim_after_the_first_ends_succeeds() {
        let folder = tempfile::tempdir().unwrap();
        drop(first(folder.path()));
        let _second = first(folder.path());
    }

    #[test]
    fn watcher_calls_back_on_a_second_start() {
        let folder = tempfile::tempdir().unwrap();
        let instance = first(folder.path());
        let (sender, receiver) = std::sync::mpsc::channel();
        instance.watch(move || {
            let _ = sender.send(());
        });
        assert!(matches!(claim(folder.path()).unwrap(), Claim::Running));
        receiver
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("the watcher calls back within its interval");
    }

    #[test]
    fn missing_folder_is_an_error() {
        let folder = tempfile::tempdir().unwrap();
        assert!(claim(&folder.path().join("missing")).is_err());
    }

    #[test]
    fn a_wake_asks_for_focus_and_for_attention() {
        use eframe::egui::{Context, UserAttentionType, ViewportCommand, ViewportId};
        let context = Context::default();
        let mut output = context.run_pass(Default::default(), super::bring_forward);
        output.textures_delta.clear(); // no renderer here to take the font texture
        let commands = &output.viewport_output[&ViewportId::ROOT].commands;
        assert!(commands.contains(&ViewportCommand::Focus), "{commands:?}");
        assert!(
            commands.contains(&ViewportCommand::RequestUserAttention(
                UserAttentionType::Informational
            )),
            "Wayland ignores Focus: {commands:?}"
        );
    }
}
