//! The system folder dialog through rfd (research R-6), on a thread of its own: the desktop
//! portal on Linux waits for the answer, and on the drawing thread that wait stopped the app.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use ui::{Dialogs, FolderAnswer, FolderPurpose};

/// The dialogs of the operating system.
#[derive(Default)]
pub struct SystemDialogs {
    answer: Option<Receiver<Option<PathBuf>>>,
}

impl Dialogs for SystemDialogs {
    fn ask_folder(&mut self, purpose: FolderPurpose) {
        let title = match purpose {
            FolderPurpose::Open => "Open a venue folder",
            FolderPurpose::SaveAs => "Save the venue into a folder",
        };
        let (send, receive) = mpsc::channel();
        let started = std::thread::Builder::new()
            .name("folder dialog".into())
            .spawn(move || {
                // The receiver is gone only when the app stopped waiting; nothing to report.
                let _ = send.send(rfd::FileDialog::new().set_title(title).pick_folder());
            });
        self.answer = started.is_ok().then_some(receive);
    }

    fn folder(&mut self) -> FolderAnswer {
        let Some(answer) = &self.answer else {
            return FolderAnswer::Cancelled;
        };
        match answer.try_recv() {
            Err(TryRecvError::Empty) => FolderAnswer::Waiting,
            Ok(Some(folder)) => {
                self.answer = None;
                FolderAnswer::Picked(folder)
            }
            Ok(None) | Err(TryRecvError::Disconnected) => {
                self.answer = None;
                FolderAnswer::Cancelled
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_dialog_gives_cancelled() {
        assert_eq!(SystemDialogs::default().folder(), FolderAnswer::Cancelled);
    }

    #[test]
    fn answer_from_the_thread_comes_once() {
        let (send, receive) = mpsc::channel();
        let mut dialogs = SystemDialogs {
            answer: Some(receive),
        };
        assert_eq!(dialogs.folder(), FolderAnswer::Waiting);
        send.send(Some(PathBuf::from("venues"))).unwrap();
        assert_eq!(dialogs.folder(), FolderAnswer::Picked("venues".into()));
        assert_eq!(dialogs.folder(), FolderAnswer::Cancelled);
    }

    #[test]
    fn a_thread_that_ends_without_an_answer_gives_cancelled() {
        let (send, receive) = mpsc::channel::<Option<PathBuf>>();
        drop(send);
        let mut dialogs = SystemDialogs {
            answer: Some(receive),
        };
        assert_eq!(dialogs.folder(), FolderAnswer::Cancelled);
    }
}
