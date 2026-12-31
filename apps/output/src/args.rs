//! The command line, checked before use.

use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

/// How the output process is started.
pub const USAGE: &str = "usage: output-process --simulator <new records file> [--port <1024 to \
                         65535>] [--slow-frames <count>:<ms>]";

/// The most time a slow frame of the simulator takes.
const MAX_SLOW_MS: u64 = 1_000;

/// The checked command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    /// The port on the loopback address.
    pub port: u16,
    /// The file the simulator writes its records to; it does not exist yet.
    pub simulator: PathBuf,
    /// The first frames of the simulator take this long each: a slow interface, for tests.
    pub slow_frames: Option<(u32, Duration)>,
}

/// Why the command line is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArgsError {
    /// An option without its value.
    NoValue(&'static str),
    /// A value out of range or of the wrong form.
    Wrong {
        /// The option.
        option: &'static str,
        /// What it takes.
        takes: &'static str,
    },
    /// No such option.
    Unknown(String),
    /// Only the simulator exists as an output.
    NoSimulator,
}

impl fmt::Display for ArgsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoValue(option) => write!(f, "{option} has no value")?,
            Self::Wrong { option, takes } => write!(f, "{option} takes {takes}")?,
            Self::Unknown(option) => write!(f, "unknown option {option:?}")?,
            Self::NoSimulator => f.write_str("--simulator is missing")?,
        }
        write!(f, "\n{USAGE}")
    }
}

impl std::error::Error for ArgsError {}

impl Args {
    /// Reads the arguments after the program name.
    pub fn parse(arguments: impl IntoIterator<Item = OsString>) -> Result<Self, ArgsError> {
        let mut arguments = arguments.into_iter();
        let mut port = link::DEFAULT_PORT;
        let mut simulator = None;
        let mut slow_frames = None;
        while let Some(option) = arguments.next() {
            let mut value = |option| arguments.next().ok_or(ArgsError::NoValue(option));
            match option.to_str() {
                Some("--port") => port = parse_port(&value("--port")?)?,
                Some("--simulator") => simulator = Some(value("--simulator")?.into()),
                Some("--slow-frames") => slow_frames = Some(parse_slow(&value("--slow-frames")?)?),
                _ => return Err(ArgsError::Unknown(option.to_string_lossy().into_owned())),
            }
        }
        Ok(Self {
            port,
            simulator: simulator.ok_or(ArgsError::NoSimulator)?,
            slow_frames,
        })
    }
}

fn parse_port(value: &OsString) -> Result<u16, ArgsError> {
    value
        .to_str()
        .and_then(|text| text.parse().ok())
        .filter(|port| *port >= 1024)
        .ok_or(ArgsError::Wrong {
            option: "--port",
            takes: "a number from 1024 to 65535",
        })
}

fn parse_slow(value: &OsString) -> Result<(u32, Duration), ArgsError> {
    value
        .to_str()
        .and_then(|text| text.split_once(':'))
        .and_then(|(count, ms)| Some((count.parse().ok()?, ms.parse().ok()?)))
        .filter(|(_, ms)| *ms <= MAX_SLOW_MS)
        .map(|(count, ms)| (count, Duration::from_millis(ms)))
        .ok_or(ArgsError::Wrong {
            option: "--slow-frames",
            takes: "<count>:<ms>, at most 1000 ms",
        })
}
