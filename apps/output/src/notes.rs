//! Lines on the error output. The output thread never waits for the program that reads them, and
//! never ends because nobody does.

use std::io::Write;
use std::sync::OnceLock;
use std::sync::mpsc::{self, SyncSender};
use std::thread;

/// Lines that may wait for a slow reader; more are left out.
const WAITING: usize = 64;

/// Passes a line to the thread that writes them.
pub fn note(line: String) {
    static WRITER: OnceLock<Option<SyncSender<String>>> = OnceLock::new();
    if let Some(writer) = WRITER.get_or_init(start) {
        // A line that finds no room is left out.
        let _ = writer.try_send(line);
    }
}

fn start() -> Option<SyncSender<String>> {
    let (sender, lines) = mpsc::sync_channel::<String>(WAITING);
    thread::Builder::new()
        .name("notes".into())
        .spawn(move || {
            for line in lines {
                let _ = writeln!(std::io::stderr(), "{line}");
            }
        })
        .ok()
        .map(|_| sender)
}
