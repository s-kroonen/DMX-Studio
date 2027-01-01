//! Writes the records of the simulator to a file (FR-023, research R-9).
//!
//! One line per record: the time in milliseconds since the start, `frame` or `device_blackout`,
//! and for a frame the changed channels (from 1, `-` for none) and the 512 values in hexadecimal.
//! `lost <count>` stands for records the writer could not keep up with.

use crate::notes::note;
use std::fmt::Write as _;
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::mpsc::{Receiver, SyncSender, TrySendError, sync_channel};
use std::thread;
use std::time::Duration;

use output::{Output, OutputError, Record, RecordKind, Simulator};
use safety::{CheckedFrame, Millis};

/// Lines that wait for the file; the output thread never waits for it.
const WAITING: usize = 256;

/// The simulator keeps at most this many records; the file holds them all.
const KEPT: usize = 256;

struct Line {
    record: Record,
    changed: Vec<usize>,
    /// Records lost before this one.
    lost: u32,
}

/// The simulator, with every record on its way to a file.
#[derive(Debug)]
pub struct Recorder {
    simulator: Simulator,
    lines: SyncSender<Line>,
    lost: u32,
    slow_frames: u32,
    slow_time: Duration,
}

impl Recorder {
    /// Records to `path`, which must not exist yet. The first frames take `slow_frames`, a
    /// count and a time, as on a slow interface.
    pub fn create(path: &Path, slow_frames: Option<(u32, Duration)>) -> io::Result<Self> {
        let file = OpenOptions::new().write(true).create_new(true).open(path)?;
        let (lines, waiting) = sync_channel(WAITING);
        thread::Builder::new()
            .name("records".into())
            .spawn(move || write_lines(file, &waiting))?;
        let (slow_frames, slow_time) = slow_frames.unwrap_or_default();
        Ok(Self {
            simulator: Simulator::new(),
            lines,
            lost: 0,
            slow_frames,
            slow_time,
        })
    }

    /// Passes the last record of the simulator to the writer.
    fn pass_on(&mut self) -> Result<(), OutputError> {
        let index = self.simulator.records().len().saturating_sub(1);
        let Some(record) = self.simulator.records().get(index) else {
            return Ok(());
        };
        let line = Line {
            record: record.clone(),
            changed: self.simulator.changed_slots(index),
            lost: self.lost,
        };
        match self.lines.try_send(line) {
            Ok(()) => self.lost = 0,
            Err(TrySendError::Full(_)) => self.lost += 1,
            // The file is gone: this output receives nothing any more.
            Err(TrySendError::Disconnected(_)) => return Err(OutputError::Disconnected),
        }
        Ok(())
    }
}

impl Output for Recorder {
    fn send(&mut self, frame: &CheckedFrame, now: Millis) -> Result<(), OutputError> {
        if self.slow_frames > 0 {
            self.slow_frames -= 1;
            thread::sleep(self.slow_time);
        }
        self.simulator.send(frame, now)?;
        self.pass_on()?;
        if self.simulator.records().len() >= KEPT {
            // Start again from this frame, so the next one compares with it.
            self.simulator = Simulator::new();
            self.simulator.send(frame, now)?;
        }
        Ok(())
    }

    fn device_blackout(&mut self, now: Millis) -> Result<(), OutputError> {
        self.simulator.device_blackout(now)?;
        self.pass_on()
    }
}

fn write_lines(mut file: File, waiting: &Receiver<Line>) {
    let mut text = String::new();
    while let Ok(line) = waiting.recv() {
        text.clear();
        format(&line, &mut text);
        // One write per record, so a reader sees whole lines; a file has no buffer to flush.
        if let Err(error) = file.write_all(text.as_bytes()) {
            note(format!("the records file cannot be written: {error}"));
            return;
        }
    }
}

fn format(line: &Line, text: &mut String) {
    // Writing to a string cannot fail.
    let at = line.record.at;
    if line.lost > 0 {
        let _ = writeln!(text, "{at} lost {}", line.lost);
    }
    match &line.record.kind {
        RecordKind::DeviceBlackout => {
            let _ = writeln!(text, "{at} device_blackout");
        }
        RecordKind::Frame(slots) => {
            let _ = write!(text, "{at} frame ");
            if line.changed.is_empty() {
                text.push('-');
            }
            for (index, slot) in line.changed.iter().enumerate() {
                let comma = if index == 0 { "" } else { "," };
                let _ = write!(text, "{comma}{}", slot + 1);
            }
            text.push(' ');
            for value in slots.iter() {
                let _ = write!(text, "{value:02x}");
            }
            text.push('\n');
        }
    }
}
