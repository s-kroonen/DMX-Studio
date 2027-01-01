//! Runs the output process and a host as two processes and reads the records of the simulator
//! (FR-023, research R-9).
//!
//! The host is the test binary itself, started again with an environment variable: every test
//! file that starts one has a test `host_process` that calls [`run_host`]. It runs the real
//! engine and takes one command per line on its standard input.
#![allow(dead_code)]

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use engine::{Engine, EngineHandle, Function, Scope, Target};
use link::{Client, Role};
use venue::{
    AngleRange, Axis, Beam, BeamShape, BlackoutStage, Calibration, Channel, DarkValue, Fixture,
    Function as V, Group, Id, Kind, Motion, Orientation, Point2, Point3, Profile, RawAddress, Room,
    Rule, SafetySettings, Shape, Size, StoredRule, Venue, VenueParts, Zone,
};

/// How long a test waits for something that must happen.
const PATIENCE: Duration = Duration::from_secs(20);

/// Ends a waiting loop that takes too long.
pub struct Deadline(Instant);

impl Deadline {
    pub fn new() -> Self {
        Self(Instant::now() + PATIENCE)
    }

    pub fn check(&self, what: &str) {
        assert!(Instant::now() < self.0, "still waiting: {what}");
    }
}

/// Names of the venue and the output process for the host.
const HOST: &str = "DMX_TEST_HOST";

/// The folder variable of the secret.
const FOLDER_VARIABLE: &str = if cfg!(windows) {
    "LOCALAPPDATA"
} else {
    "XDG_RUNTIME_DIR"
};

pub fn id(text: &str) -> Id {
    Id::new(text).unwrap()
}

// ---------------------------------------------------------------------------------------------
// Venues

/// First channel of the head `spot`: pan 1 and 2, tilt 3 and 4, dimmer 5.
pub const PAN: usize = 1;
pub const TILT: usize = 3;
pub const SPOT_DIMMER: usize = 5;
/// The PAR `wash`: dimmer 10, red 11, green 12, blue 13.
pub const WASH_DIMMER: usize = 10;
pub const WASH_RED: usize = 11;

fn channel(number: u16, function: V) -> Channel {
    Channel {
        number,
        function,
        label: String::new(),
        default: 0,
        ranges: Vec::new(),
        limit: None,
    }
}

fn par() -> Profile {
    Profile {
        id: id("par"),
        name: "PAR".into(),
        manufacturer: "Test".into(),
        mode: "4ch".into(),
        source: None,
        kind: Kind::Par,
        channel_count: 4,
        channels: vec![
            channel(1, V::Dimmer),
            channel(2, V::Red),
            channel(3, V::Green),
            channel(4, V::Blue),
        ],
        pan: None,
        tilt: None,
        beam: Beam {
            shape: BeamShape::Cone,
            angle_deg: AngleRange {
                min: 15.0,
                max: 15.0,
            },
            margin_deg: 5.0,
        },
        dark: vec![DarkValue {
            channel: 1,
            value: 0,
        }],
        program_ranges: Vec::new(),
        parts: Vec::new(),
        calibration: Calibration::default(),
        motion: None,
        dimmer_response_ms: None,
    }
}

fn head() -> Profile {
    let mut head = par();
    head.id = id("head");
    head.kind = Kind::MovingHead;
    head.channel_count = 5;
    head.channels = vec![
        channel(1, V::Pan),
        channel(2, V::PanFine),
        channel(3, V::Tilt),
        channel(4, V::TiltFine),
        channel(5, V::Dimmer),
    ];
    let axis = |coarse, range_deg| {
        Some(Axis {
            coarse,
            fine: Some(coarse + 1),
            range_deg,
        })
    };
    head.pan = axis(1, 540.0);
    head.tilt = axis(3, 270.0);
    head.dark[0].channel = 5;
    head.motion = Some(Motion {
        pan_deg_per_s: Some(1_000.0),
        tilt_deg_per_s: Some(500.0),
    });
    head
}

fn placed(name: &str, profile: &str, channel: u16, x: f64) -> Fixture {
    Fixture {
        id: id(name),
        name: name.into(),
        profile: id(profile),
        address: RawAddress {
            universe: 1,
            channel,
        },
        position: Point3 { x, y: 0.0, z: 3.0 },
        // Base up: pan 0 and tilt 0 (DMX 32767) point straight down.
        orientation: Orientation {
            yaw_deg: 0.0,
            pitch_deg: 180.0,
            roll_deg: 0.0,
        },
        invert_pan: false,
        invert_tilt: false,
        pan_offset_deg: 0.0,
        tilt_offset_deg: 0.0,
        limits: Vec::new(),
        default_wait_ms: 1_000,
        zone_protection: true,
    }
}

fn under_the_head(rule: Rule) -> Zone {
    let corner = |xy, z| Point3 { x: xy, y: xy, z };
    Zone {
        id: id("zone"),
        name: "Zone".into(),
        shape: Shape::Box {
            min: corner(-0.5, 0.0),
            max: corner(0.5, 0.5),
        },
        rule: StoredRule::Known(rule),
    }
}

/// A venue by name:
///
/// - `plain`: the head and the PAR, no zones, hard blackout on a fault;
/// - `normal-fault`: the same with normal blackout on a fault;
/// - `dark`, `keep-out`: a zone with that rule straight under the head;
/// - `dark-steps`, `keep-out-steps`: the same with steps on;
/// - `full`: 128 PARs that fill the universe, in the group `all`.
pub fn venue_parts(name: &str) -> VenueParts {
    let mut parts = VenueParts {
        id: id("venue"),
        name: "Venue".into(),
        profiles: vec![head(), par()],
        fixtures: vec![
            placed("spot", "head", 1, 0.0),
            placed("wash", "par", 10, 8.0),
        ],
        groups: vec![Group {
            id: id("all"),
            name: "All".into(),
            color: "#ff0000".into(),
            fixtures: vec![id("spot"), id("wash")],
        }],
        room: Some(Room {
            name: "Room".into(),
            size: Size {
                width: 20.0,
                depth: 20.0,
                height: 6.0,
            },
            floor: [(-10.0, -10.0), (10.0, -10.0), (10.0, 10.0), (-10.0, 10.0)]
                .map(|(x, y)| Point2 { x, y })
                .to_vec(),
        }),
        zones: Some(Vec::new()),
        safety: SafetySettings::default(),
    };
    match name {
        "plain" => {}
        "normal-fault" => parts.safety.fault_blackout = BlackoutStage::Normal,
        "dark" => parts.zones = Some(vec![under_the_head(Rule::Dark)]),
        "keep-out" => parts.zones = Some(vec![under_the_head(Rule::KeepOut)]),
        "dark-steps" | "keep-out-steps" => {
            let zone = name.trim_end_matches("-steps");
            parts.zones = venue_parts(zone).zones;
            parts.safety.steps = true;
        }
        "full" => {
            parts.fixtures = (0..128)
                .map(|n| placed(&format!("par-{n}"), "par", 1 + 4 * n, 0.0))
                .collect();
            parts.groups[0].fixtures = parts.fixtures.iter().map(|f| f.id.clone()).collect();
        }
        other => panic!("no venue {other}"),
    }
    parts
}

/// The 16-bit value of an angle on an axis of `range` degrees.
pub fn dmx(degrees: f64, range: f64) -> u16 {
    (32_767.0 + degrees / range * 65_535.0).round() as u16
}

/// The 16-bit value at a coarse channel.
pub fn axis(slots: &[u8; 512], coarse: usize) -> u16 {
    u16::from_be_bytes([slots[coarse - 1], slots[coarse]])
}

// ---------------------------------------------------------------------------------------------
// Records

/// One line of the records file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Record {
    Frame {
        at: u64,
        /// The changed channels, from 1.
        changed: Vec<usize>,
        slots: Box<[u8; 512]>,
    },
    DeviceBlackout {
        at: u64,
    },
}

impl Record {
    pub fn at(&self) -> u64 {
        match self {
            Self::Frame { at, .. } | Self::DeviceBlackout { at } => *at,
        }
    }

    pub fn slots(&self) -> Option<&[u8; 512]> {
        match self {
            Self::Frame { slots, .. } => Some(slots),
            Self::DeviceBlackout { .. } => None,
        }
    }

    /// The value of a channel, from 1.
    pub fn value(&self, channel: usize) -> Option<u8> {
        self.slots().map(|slots| slots[channel - 1])
    }

    /// True for a frame that lights the head or the PAR.
    pub fn is_lit(&self) -> bool {
        self.value(SPOT_DIMMER) > Some(0) || self.value(WASH_DIMMER) > Some(0)
    }

    pub fn is_dark(&self) -> bool {
        self.slots().is_some() && !self.is_lit()
    }

    fn parse(line: &str) -> Self {
        let mut words = line.split(' ');
        let at = words.next().unwrap().parse().unwrap();
        match words.next().unwrap() {
            "device_blackout" => Self::DeviceBlackout { at },
            "frame" => {
                let changed = match words.next().unwrap() {
                    "-" => Vec::new(),
                    list => list.split(',').map(|c| c.parse().unwrap()).collect(),
                };
                let hex = words.next().unwrap();
                assert_eq!(hex.len(), 1_024, "{line}");
                let slots = std::array::from_fn(|i| {
                    u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap()
                });
                Self::Frame {
                    at,
                    changed,
                    slots: Box::new(slots),
                }
            }
            other => panic!("record {other}: {line}"),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The output process

/// A child that ends with the test.
struct Kill(Child);

impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A running output process with the simulator.
pub struct OutputProcess {
    child: Kill,
    pub port: u16,
    folder: PathBuf,
    records: PathBuf,
}

/// A fresh folder for one test.
pub fn new_folder() -> PathBuf {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let count = COUNT.fetch_add(1, Ordering::Relaxed);
    let name = format!("dmx-output-{}-{count}", std::process::id());
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir(&folder).unwrap();
    folder
}

/// The output process with these arguments and its private folder below `folder`.
pub fn command(folder: &Path, arguments: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_output-process"));
    command
        .args(arguments)
        .env(FOLDER_VARIABLE, folder)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

/// A port that was free a moment ago.
pub fn free_port() -> u16 {
    let socket = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    socket.local_addr().unwrap().port()
}

impl Drop for OutputProcess {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

impl OutputProcess {
    pub fn start() -> Self {
        Self::start_with(&[])
    }

    pub fn start_with(more: &[&str]) -> Self {
        // Another program can take the free port first, so try again.
        for _ in 0..5 {
            if let Some(process) = Self::try_start(free_port(), more) {
                return process;
            }
        }
        panic!("the output process does not start");
    }

    pub fn try_start(port: u16, more: &[&str]) -> Option<Self> {
        let folder = new_folder();
        let records = folder.join("records.txt");
        let port_text = port.to_string();
        let mut arguments = vec!["--port", &port_text, "--simulator"];
        arguments.push(records.to_str().unwrap());
        arguments.extend_from_slice(more);
        let mut child = Kill(command(&folder, &arguments).spawn().unwrap());
        let mut line = String::new();
        let stdout = child.0.stdout.take().unwrap();
        BufReader::new(stdout).read_line(&mut line).unwrap();
        let stderr = child.0.stderr.take().unwrap();
        thread::spawn(move || print_errors(stderr));
        line.starts_with("listening").then_some(Self {
            child,
            port,
            folder,
            records,
        })
    }

    pub fn kill(&mut self) {
        self.child.0.kill().unwrap();
        self.child.0.wait().unwrap();
    }

    /// The folder of the secret.
    pub fn secret_folder(&self) -> PathBuf {
        link::secret_folder(|_| Some(self.folder.clone().into())).unwrap()
    }

    /// Connects a client of this test process.
    pub fn client(&self, role: Role) -> Client {
        Client::connect(self.port, &self.secret_folder(), role).unwrap()
    }

    /// Every whole record so far.
    pub fn records(&self) -> Vec<Record> {
        let text = std::fs::read_to_string(&self.records).unwrap();
        let whole = text.rfind('\n').map_or("", |end| &text[..end]);
        whole.lines().map(Record::parse).collect()
    }

    /// Waits until a record from index `from` on passes; its index.
    pub fn wait_for(&self, from: usize, what: &str, passes: impl Fn(&Record) -> bool) -> usize {
        let deadline = Instant::now() + PATIENCE;
        loop {
            let records = self.records();
            let found = records.iter().skip(from).position(&passes);
            if let Some(index) = found {
                return from + index;
            }
            if Instant::now() > deadline {
                panic!("no record: {what}; last: {:?}", records.last());
            }
            thread::sleep(Duration::from_millis(10));
        }
    }

    /// Lets this many more records come in; all of them.
    pub fn more(&self, count: usize) -> Vec<Record> {
        let from = self.records().len();
        self.wait_for(from + count - 1, "the loop goes on", |_| true);
        self.records()
    }
}

/// Passes the errors of the output process on to the output of the test.
fn print_errors(errors: ChildStderr) {
    for line in BufReader::new(errors).lines().map_while(Result::ok) {
        eprintln!("[output] {line}");
    }
}

// ---------------------------------------------------------------------------------------------
// The host

/// A running host with the real engine.
pub struct Host {
    child: Kill,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl Host {
    /// Starts a host with a venue and waits until its requests go out.
    pub fn start(output: &OutputProcess, venue: &str) -> Self {
        let host = Self::start_only(output, venue);
        assert_eq!(host.1, "Running");
        host.0
    }

    /// Starts a host; its state, or why it did not connect.
    pub fn start_only(output: &OutputProcess, venue: &str) -> (Self, String) {
        // nosemgrep: opengrep.rules.open.rust.lang.security.current-exe -- E-006
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["host_process", "--exact", "--nocapture"])
            .env(HOST, format!("{} {venue}", output.port))
            .env(FOLDER_VARIABLE, &output.folder)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let input = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        let mut host = Self {
            child: Kill(child),
            input,
            output: stdout,
        };
        let state = host.reply();
        (host, state)
    }

    /// Sends a command without waiting for its reply.
    pub fn say(&mut self, command: &str) {
        writeln!(self.input, "{command}").unwrap();
        self.input.flush().unwrap();
    }

    /// Sends a command and gives its reply.
    pub fn ask(&mut self, command: &str) -> String {
        self.say(command);
        self.reply()
    }

    /// Sends commands that must be accepted.
    pub fn run(&mut self, commands: &[&str]) {
        for command in commands {
            assert_eq!(self.ask(command), "ok", "{command}");
        }
    }

    fn reply(&mut self) -> String {
        loop {
            let mut line = String::new();
            let read = self.output.read_line(&mut line).unwrap();
            assert!(read > 0, "the host ended");
            // The test runner prints lines of its own.
            if let Some(reply) = line.strip_prefix("> ") {
                return reply.trim_end().to_owned();
            }
        }
    }

    /// Kills the host as a crash does.
    pub fn kill(&mut self) {
        self.child.0.kill().unwrap();
        self.child.0.wait().unwrap();
    }
}

fn say(reply: &str) {
    // The test runner may have left a line open.
    println!("\n> {reply}");
}

/// The host side; does nothing in a normal test run.
pub fn run_host() {
    let Ok(setup) = std::env::var(HOST) else {
        return;
    };
    let (port, name) = setup.split_once(' ').unwrap();
    let engine = Engine::new(Venue::build(venue_parts(name)));
    let link = match connect(port) {
        Ok(link) => link,
        Err(error) => return say(&error),
    };
    let mut handle = engine::spawn(engine, link);
    say(&wait_until_running(&handle));
    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        let words: Vec<&str> = line.split(' ').collect();
        let reply = obey(&mut handle, &words);
        say(&reply);
    }
}

fn connect(port: &str) -> Result<Client, String> {
    let folder = link::secret_folder(std::env::var_os).unwrap();
    Client::connect(port.parse().unwrap(), &folder, Role::Host).map_err(|e| e.to_string())
}

fn wait_until_running(handle: &EngineHandle) -> String {
    let deadline = Instant::now() + PATIENCE;
    while handle.link_state() == engine::LinkState::Starting && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(1));
    }
    format!("{:?}", handle.link_state())
}

fn target(name: &str) -> Target {
    if name == "all" {
        Target::Group(id(name))
    } else {
        Target::Fixture(id(name))
    }
}

fn result<T, E: std::fmt::Display>(result: Result<T, E>) -> String {
    result.map_or_else(|error| error.to_string(), |_| "ok".into())
}

fn obey(handle: &mut EngineHandle, words: &[&str]) -> String {
    match words {
        ["set", name, function, value] => {
            let function = match *function {
                "dimmer" => Function::Dimmer,
                "red" => Function::Red,
                "pan" => Function::Pan,
                "tilt" => Function::Tilt,
                other => return format!("no function {other}"),
            };
            let value = value.parse().unwrap();
            result(handle.with(|e| e.set(&target(name), function, value)))
        }
        ["aim", tilt, dimmer] => aim(handle, tilt.parse().unwrap(), dimmer.parse().unwrap()),
        ["clear", name] => result(handle.with(|e| e.clear(&target(name)))),
        ["blackout", stage] => {
            let stage = match *stage {
                "hard" => BlackoutStage::Hard,
                _ => BlackoutStage::Normal,
            };
            handle.with(|e| e.blackout(stage));
            "ok".into()
        }
        ["release"] => {
            handle.with(Engine::release);
            "ok".into()
        }
        ["protection", on] => {
            result(handle.with(|e| e.set_zone_protection(Scope::Venue, *on == "on")))
        }
        ["venue", name] => {
            let venue = Venue::build(venue_parts(name));
            result(handle.with(|e| e.update_venue(venue)))
        }
        ["rate", hz] => result(handle.with(|e| e.set_rate(hz.parse().unwrap()))),
        ["state"] => format!("{:?}", handle.link_state()),
        ["period"] => handle.status().map_or(0, |s| s.period_us).to_string(),
        ["overruns"] => handle.status().map_or(0, |s| s.overruns).to_string(),
        ["lateness"] => {
            let lateness = handle.lateness();
            let p99 = lateness.percentile(99);
            format!("{} {p99} {}", lateness.count, lateness.max_us)
        }
        ["chase", seconds] => chase(handle, seconds.parse().unwrap()),
        ["reconnect", port] => match connect(port) {
            Ok(link) => {
                handle.reconnect(link);
                wait_until_running(handle)
            }
            Err(error) => error,
        },
        ["bye"] => {
            handle.stop();
            "ok".into()
        }
        ["freeze"] => handle.with(|_| {
            say("ok");
            loop {
                thread::sleep(PATIENCE);
            }
        }),
        other => format!("no command {other:?}"),
    }
}

/// Aims the head at tilt degrees, pan in the middle, and sets its dimmer in one update.
fn aim(handle: &EngineHandle, tilt: f64, dimmer: u16) -> String {
    let spot = target("spot");
    result(handle.with(|engine| {
        engine.set(&spot, Function::Pan, dmx(0.0, 540.0))?;
        engine.set(&spot, Function::Tilt, dmx(tilt, 270.0))?;
        engine.set(&spot, Function::Dimmer, dimmer)
    }))
}

/// Changes every channel of the venue `full` between two updates, for some seconds.
fn chase(handle: &EngineHandle, seconds: u64) -> String {
    let end = Instant::now() + Duration::from_secs(seconds);
    let mut value = 0;
    while Instant::now() < end {
        value = value % 255 + 1;
        handle.with(|engine| {
            for function in [
                Function::Dimmer,
                Function::Red,
                Function::Green,
                Function::Blue,
            ] {
                engine.set(&target("all"), function, value).unwrap();
            }
        });
        thread::sleep(Duration::from_millis(20));
    }
    "ok".into()
}
