//! Fixture profiles: channels, ranges, beam, dark values, program ranges and parts.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{Id, Item, Problem};

/// The highest DMX value.
const MAX_VALUE: u16 = 255;

/// One kind of light in one channel mode.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    /// Identifier, also the file name.
    pub id: Id,
    /// Name for the operator, 1 to 128 characters.
    pub name: String,
    /// Maker.
    pub manufacturer: String,
    /// Channel mode, as the maker names it.
    pub mode: String,
    /// The library profile this copy came from (FR-022).
    pub source: Option<Source>,
    /// What kind of light it is.
    pub kind: Kind,
    /// Number of DMX channels, 1 to 512.
    pub channel_count: u16,
    /// The channels with their function and ranges.
    pub channels: Vec<Channel>,
    /// Pan axis, for moving lights.
    pub pan: Option<Axis>,
    /// Tilt axis, for moving lights.
    pub tilt: Option<Axis>,
    /// The beam; a 25 degree cone with a 5 degree margin when the file has none (FR-002).
    #[serde(default)]
    pub beam: Beam,
    /// Channel values that make the light dark (FR-003).
    pub dark: Vec<DarkValue>,
    /// Value ranges that start built-in programs, movement or a reset (FR-003).
    pub program_ranges: Vec<ProgramRange>,
    /// Separate cells of one fixture (FR-004).
    pub parts: Vec<Part>,
    /// How this make points at its reference pan and tilt (DMX-13 FR-013). Left out of the file
    /// when it is the default, so a venue without calibrations saves the same bytes as before.
    #[serde(default, skip_serializing_if = "Calibration::is_default")]
    pub calibration: Calibration,
    /// The slowest speed of pan and tilt, at any value of a speed channel (DMX-14 R-3). Without
    /// it, the fixture's default wait stands for a full travel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motion: Option<Motion>,
    /// Time from the dark value to a dark light, 0 to 10,000 ms (DMX-14 FR-011). Without it, the
    /// dark value goes out one update before a move.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dimmer_response_ms: Option<u32>,
}

/// The slowest pan and tilt speed of a head, in degrees per second; each one only on a profile
/// with that axis.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Motion {
    /// Pan speed; finite and above 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pan_deg_per_s: Option<f64>,
    /// Tilt speed; finite and above 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tilt_deg_per_s: Option<f64>,
}

/// The lowest and highest value a channel may send (DMX-14 FR-002).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limit {
    /// Lowest value, 0 to 255.
    pub min: u16,
    /// Highest value, 0 to 255, at least `min`.
    pub max: u16,
}

/// The longest dimmer response time a profile may state, in milliseconds.
pub const MAX_DIMMER_RESPONSE_MS: u32 = 10_000;

/// Where the beam of a make points at a reference pan and tilt, relative to the housing: the
/// front of the housing is the side of the display, `z` points out of the base (DMX-13 FR-013).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Calibration {
    /// Pan DMX value of the reference, 8 or 16 bit after the axis; missing means the middle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pan_reference: Option<u16>,
    /// Tilt DMX value of the reference; missing means the middle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tilt_reference: Option<u16>,
    /// Angle of the beam around the base from the housing front, counterclockwise seen from above
    /// the base, at the reference.
    #[serde(default)]
    pub front_deg: f64,
    /// Angle of the beam up from the base plane at the reference; 90 is straight out of the base.
    #[serde(default = "straight_out")]
    pub up_deg: f64,
    /// Which way pan turns as its DMX value rises.
    #[serde(default)]
    pub pan_direction: AxisDirection,
    /// Which way tilt turns as its DMX value rises.
    #[serde(default)]
    pub tilt_direction: AxisDirection,
}

/// Whether an axis turns the normal way or mirrored.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AxisDirection {
    /// Pan counterclockwise seen from above the base, tilt up from the base plane.
    #[default]
    Normal,
    /// The other way.
    Mirrored,
}

fn straight_out() -> f64 {
    90.0
}

impl Default for Calibration {
    fn default() -> Self {
        Self {
            pan_reference: None,
            tilt_reference: None,
            front_deg: 0.0,
            up_deg: straight_out(),
            pan_direction: AxisDirection::Normal,
            tilt_direction: AxisDirection::Normal,
        }
    }
}

impl Calibration {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

impl Axis {
    /// The highest DMX value of the axis: 65535 with a fine channel, 255 without.
    pub fn max_value(&self) -> u16 {
        if self.fine.is_some() { u16::MAX } else { 255 }
    }

    /// The middle DMX value, rounded down: 32767 or 127.
    pub fn middle(&self) -> u16 {
        self.max_value() / 2
    }
}

/// Where a venue's copy of a profile came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// The library profile.
    pub library_id: Id,
    /// Its revision when copied.
    pub revision: u32,
}

/// The kind of light.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Moving head.
    MovingHead,
    /// PAR can.
    Par,
    /// Bar with several cells.
    LightBar,
    /// Laser: imported and kept, never driven (FR-017).
    Laser,
    /// Smoke or haze machine.
    Smoke,
    /// Anything else.
    Other,
}

/// One DMX channel of a profile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Channel {
    /// Channel number within the profile, 1 to `channel_count`.
    pub number: u16,
    /// What the channel does.
    pub function: Function,
    /// Label for a custom channel; may be empty.
    #[serde(default)]
    pub label: String,
    /// Value at start, 0 to 255.
    pub default: u16,
    /// Named value ranges; a function sharing the channel is a range with that function.
    pub ranges: Vec<NamedRange>,
    /// The values this channel may send; the full range when missing (DMX-14 FR-002).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<Limit>,
}

/// What a channel does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Function {
    Dimmer,
    Strobe,
    Shutter,
    Red,
    Green,
    Blue,
    White,
    Amber,
    Uv,
    Pan,
    PanFine,
    Tilt,
    TiltFine,
    PanTiltSpeed,
    ColorWheel,
    GoboWheel,
    GoboRotation,
    Prism,
    Focus,
    Zoom,
    Macro,
    Mode,
    Reset,
    Custom,
}

/// A named value range of a channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NamedRange {
    /// Name for the operator.
    pub label: String,
    /// The function this range drives, when it shares the channel with another.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub function: Option<Function>,
    /// Lowest value.
    pub min: u16,
    /// Highest value, at most 255.
    pub max: u16,
}

/// A pan or tilt axis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Axis {
    /// Coarse channel number.
    pub coarse: u16,
    /// Fine channel number, if any.
    pub fine: Option<u16>,
    /// Full travel in degrees, above 0 and at most 720.
    pub range_deg: f64,
}

/// The shape of a beam; the cone is the only one (FR-002).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BeamShape {
    /// A full cone.
    Cone,
}

/// The beam a profile throws.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Beam {
    /// Shape.
    pub shape: BeamShape,
    /// Full angle in degrees: one value, or a range with zoom.
    pub angle_deg: AngleRange,
    /// Safety margin on each side, in degrees.
    pub margin_deg: f64,
}

/// An angle range in degrees.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AngleRange {
    /// Narrowest.
    pub min: f64,
    /// Widest.
    pub max: f64,
}

impl Default for Beam {
    fn default() -> Self {
        Self {
            shape: BeamShape::Cone,
            angle_deg: AngleRange {
                min: 25.0,
                max: 25.0,
            },
            margin_deg: 5.0,
        }
    }
}

/// One channel value of the dark state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DarkValue {
    /// Channel number within the profile.
    pub channel: u16,
    /// Value, 0 to 255.
    pub value: u16,
}

/// What a program range starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProgramKind {
    /// A built-in show program.
    Program,
    /// Movement the software does not control.
    Movement,
    /// A reset of the fixture.
    Reset,
}

/// A value range that starts something the software does not control.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgramRange {
    /// Channel number within the profile.
    pub channel: u16,
    /// Lowest value.
    pub min: u16,
    /// Highest value.
    pub max: u16,
    /// What it starts.
    pub kind: ProgramKind,
}

/// The kind of a part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum PartKind {
    Spot,
    Derby,
    Wash,
    Other,
}

/// One cell of a fixture with several cells.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    /// Identifier within the profile.
    pub id: Id,
    /// Name for the operator.
    pub label: String,
    /// Kind of cell.
    pub kind: PartKind,
    /// Function to channel number.
    pub channels: BTreeMap<Function, u16>,
    /// Order along the fixture.
    pub position: i32,
}

impl Profile {
    /// Every problem with this profile. An error switches the fixtures of the profile off; a
    /// warning leaves them on.
    pub fn check(&self) -> Vec<Problem> {
        let mut reasons = Vec::new();
        self.check_basics(&mut reasons);
        self.check_channels(&mut reasons);
        self.check_axes(&mut reasons);
        self.check_beam(&mut reasons);
        self.check_calibration(&mut reasons);
        self.check_dark_and_programs(&mut reasons);
        self.check_parts(&mut reasons);
        self.check_motion(&mut reasons);
        let item = || Item::Profile(self.id.clone());
        let mut problems: Vec<Problem> = reasons
            .into_iter()
            .map(|reason| Problem::error(item(), reason))
            .collect();
        for dark in &self.dark {
            let function = self.function_of(dark.channel);
            if (1..=MAX_VALUE).contains(&dark.value)
                && matches!(function, Some(Function::Dimmer | Function::Shutter))
            {
                problems.push(Problem::warning(
                    item(),
                    format!(
                        "channel {} is dark at {}: hard blackout sends 0 on this \
                         channel, which may not be dark",
                        dark.channel, dark.value
                    ),
                ));
            }
        }
        problems
    }

    /// The function of a channel number; `None` when the profile does not list it.
    pub fn function_of(&self, channel: u16) -> Option<Function> {
        self.channels
            .iter()
            .find(|c| c.number == channel)
            .map(|c| c.function)
    }

    /// The value that keeps a program channel from starting anything: the channel default when
    /// it lies outside every program range of the channel, otherwise the lowest value outside
    /// them (DMX-14 R-9). `None` when every value starts something, or the channel has no
    /// program range.
    pub fn program_off_value(&self, channel: u16) -> Option<u8> {
        let ranges = || self.program_ranges.iter().filter(|r| r.channel == channel);
        ranges().next()?;
        let outside = |value: u16| ranges().all(|r| value < r.min || value > r.max);
        let default = self
            .channels
            .iter()
            .find(|c| c.number == channel)
            .map_or(0, |c| c.default);
        let value = if default <= MAX_VALUE && outside(default) {
            default
        } else {
            (0..=MAX_VALUE).find(|v| outside(*v))?
        };
        u8::try_from(value).ok()
    }

    /// True when a dark value sits on a dimmer or shutter channel, so the light can go dark
    /// while its beam stays where it is (DMX-14 FR-013).
    pub fn has_dimmer_or_shutter_dark(&self) -> bool {
        self.dark.iter().any(|d| {
            matches!(
                self.function_of(d.channel),
                Some(Function::Dimmer | Function::Shutter)
            )
        })
    }

    fn check_motion(&self, reasons: &mut Vec<String>) {
        if let Some(motion) = self.motion {
            for (name, speed, axis) in [
                ("pan", motion.pan_deg_per_s, &self.pan),
                ("tilt", motion.tilt_deg_per_s, &self.tilt),
            ] {
                let Some(speed) = speed else { continue };
                if !(speed.is_finite() && speed > 0.0) {
                    reasons.push(format!(
                        "{name} speed {speed} degrees per second needs a finite number above 0"
                    ));
                }
                if axis.is_none() {
                    reasons.push(format!("a {name} speed without a {name} axis"));
                }
            }
        }
        if let Some(ms) = self.dimmer_response_ms
            && ms > MAX_DIMMER_RESPONSE_MS
        {
            reasons.push(format!(
                "dimmer response {ms} ms is outside 0 to {MAX_DIMMER_RESPONSE_MS}"
            ));
        }
    }

    fn in_range(&self, channel: u16) -> bool {
        (1..=self.channel_count).contains(&channel)
    }

    fn check_basics(&self, reasons: &mut Vec<String>) {
        let length = self.name.chars().count();
        if !(1..=128).contains(&length) {
            reasons.push(format!("name has {length} characters; 1 to 128 allowed"));
        }
        if !(1..=512).contains(&self.channel_count) {
            reasons.push(format!(
                "channel count {} is outside 1 to 512",
                self.channel_count
            ));
        }
    }

    fn check_channels(&self, reasons: &mut Vec<String>) {
        let mut seen = BTreeSet::new();
        for channel in &self.channels {
            let n = channel.number;
            if !self.in_range(n) {
                reasons.push(format!(
                    "channel {n} is outside 1 to {}",
                    self.channel_count
                ));
            }
            if !seen.insert(n) {
                reasons.push(format!(
                    "channel {n} is listed twice; a shared channel is one channel with a range per function"
                ));
            }
            if channel.default > MAX_VALUE {
                reasons.push(format!(
                    "channel {n}: default {} is above 255",
                    channel.default
                ));
            }
            check_ranges(n, &channel.ranges, reasons);
            if let Some(limit) = channel.limit
                && (limit.min > limit.max || limit.max > MAX_VALUE)
            {
                reasons.push(format!(
                    "channel {n}: limit {} to {} needs min <= max <= 255",
                    limit.min, limit.max
                ));
            }
            if let (Some(limit), Some(off)) = (channel.limit, self.program_off_value(n))
                && !(limit.min..=limit.max).contains(&u16::from(off))
            {
                reasons.push(off_value_excluded(n, limit.min, limit.max, off));
            }
        }
    }

    fn check_axes(&self, reasons: &mut Vec<String>) {
        for (name, axis, function) in [
            ("pan", &self.pan, Function::Pan),
            ("tilt", &self.tilt, Function::Tilt),
        ] {
            let Some(axis) = axis else {
                if self.channels.iter().any(|c| c.function == function) {
                    reasons.push(format!(
                        "a {name} channel without a {name} range; aiming needs the range"
                    ));
                }
                continue;
            };
            for channel in std::iter::once(axis.coarse).chain(axis.fine) {
                if !self.in_range(channel) {
                    reasons.push(format!("{name} channel {channel} is outside the profile"));
                }
            }
            if !(axis.range_deg > 0.0 && axis.range_deg <= 720.0) {
                reasons.push(format!(
                    "{name} range {} degrees is outside 0 to 720",
                    axis.range_deg
                ));
            }
        }
    }

    fn check_beam(&self, reasons: &mut Vec<String>) {
        let AngleRange { min, max } = self.beam.angle_deg;
        if !(min > 0.0 && min <= max && max <= 180.0) {
            reasons.push(format!(
                "beam angle {min} to {max} degrees: needs 0 < narrowest <= widest <= 180"
            ));
        }
        let margin = self.beam.margin_deg;
        if !(0.0..=45.0).contains(&margin) {
            reasons.push(format!("beam margin {margin} degrees is outside 0 to 45"));
        }
    }

    fn check_calibration(&self, reasons: &mut Vec<String>) {
        let c = &self.calibration;
        for (name, value) in [("front", c.front_deg), ("up", c.up_deg)] {
            if !(value.is_finite() && (-360.0..=360.0).contains(&value)) {
                reasons.push(format!(
                    "calibration {name} {value} degrees is outside -360 to 360"
                ));
            }
        }
        for (name, reference, axis) in [
            ("pan", c.pan_reference, &self.pan),
            ("tilt", c.tilt_reference, &self.tilt),
        ] {
            // A profile without the axis ignores its reference (data-model.md).
            if let (Some(value), Some(axis)) = (reference, axis)
                && value > axis.max_value()
            {
                reasons.push(format!(
                    "calibration {name} reference {value} is above {}",
                    axis.max_value()
                ));
            }
        }
    }

    fn check_dark_and_programs(&self, reasons: &mut Vec<String>) {
        if self.dark.is_empty() {
            reasons.push("no dark values: the profile must state how the light goes dark".into());
        }
        for dark in &self.dark {
            if !self.in_range(dark.channel) || dark.value > MAX_VALUE {
                reasons.push(format!(
                    "dark value {} on channel {} is outside the profile or above 255",
                    dark.value, dark.channel
                ));
            }
        }
        for range in &self.program_ranges {
            if !self.in_range(range.channel) || range.min > range.max || range.max > MAX_VALUE {
                reasons.push(format!(
                    "program range {} to {} on channel {} is invalid",
                    range.min, range.max, range.channel
                ));
            }
        }
        let channels: BTreeSet<u16> = self.program_ranges.iter().map(|r| r.channel).collect();
        for channel in channels {
            if self.program_off_value(channel).is_none() {
                reasons.push(format!(
                    "program channel {channel} has no off value: every value starts something"
                ));
            }
        }
    }

    fn check_parts(&self, reasons: &mut Vec<String>) {
        for part in &self.parts {
            for channel in part.channels.values() {
                if !self.in_range(*channel) {
                    reasons.push(format!(
                        "part {} uses channel {channel} outside the profile",
                        part.id
                    ));
                }
            }
        }
    }
}

/// A label cut to 40 characters for a reason, so a long label repeated in many reasons cannot
/// fill memory.
fn short(label: &str) -> String {
    let mut cut: String = label.chars().take(40).collect();
    if cut.len() < label.len() {
        cut.push('…');
    }
    cut
}

fn check_ranges(channel: u16, ranges: &[NamedRange], reasons: &mut Vec<String>) {
    for range in ranges {
        if range.min > range.max || range.max > MAX_VALUE {
            reasons.push(format!(
                "channel {channel}: range '{}' {} to {} needs min <= max <= 255",
                range.label, range.min, range.max
            ));
        }
    }
    // Sweep in value order: one reason per range that overlaps an earlier one, never one per pair.
    let mut sorted: Vec<&NamedRange> = ranges.iter().collect();
    sorted.sort_by_key(|r| (r.min, r.max));
    let mut reach: Option<&NamedRange> = None;
    for range in sorted {
        match reach {
            Some(holder) if range.min <= holder.max => {
                reasons.push(format!(
                    "channel {channel}: ranges '{}' and '{}' overlap",
                    short(&holder.label),
                    short(&range.label)
                ));
                if range.max > holder.max {
                    reach = Some(range);
                }
            }
            _ => reach = Some(range),
        }
    }
}

/// The reason a limit on a program channel is an error: blackout and a refused program send the
/// off value, which the limit would forbid (owner, 2026-12-10).
pub(crate) fn off_value_excluded(channel: u16, min: u16, max: u16, off: u8) -> String {
    format!(
        "channel {channel}: limit {min} to {max} excludes the off value {off}, which blackout          and a refused program send"
    )
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// What a case expects in the reason, and the change that causes it.
    type Case = (&'static str, Box<dyn Fn(&mut Profile)>);

    fn id(text: &str) -> Id {
        Id::new(text).unwrap()
    }

    fn channel(number: u16, function: Function) -> Channel {
        Channel {
            number,
            function,
            label: String::new(),
            default: 0,
            ranges: Vec::new(),
            limit: None,
        }
    }

    fn range(label: &str, function: Option<Function>, min: u16, max: u16) -> NamedRange {
        NamedRange {
            label: label.into(),
            function,
            min,
            max,
        }
    }

    /// The 14-channel RGBW moving head of the v1 file, by hand.
    pub(crate) fn moving_head_14ch() -> Profile {
        let mut dimmer = channel(6, Function::Dimmer);
        dimmer.default = 255;
        dimmer.ranges = vec![
            range("Dimmer", Some(Function::Dimmer), 10, 134),
            range("Strobe", Some(Function::Strobe), 135, 239),
        ];
        let mut channels = vec![
            channel(1, Function::Pan),
            channel(2, Function::PanFine),
            channel(3, Function::Tilt),
            channel(4, Function::TiltFine),
            channel(5, Function::PanTiltSpeed),
            dimmer,
            channel(7, Function::Red),
            channel(8, Function::Green),
            channel(9, Function::Blue),
            channel(10, Function::White),
            channel(11, Function::Macro),
            channel(12, Function::Custom),
            channel(13, Function::Macro),
            channel(14, Function::Reset),
        ];
        channels[11].label = "Color Macro Speed".into();
        Profile {
            id: id("generic-rgbw-moving-head-14ch"),
            name: "Generic RGBW Moving Head (14ch)".into(),
            manufacturer: "Generic".into(),
            mode: "14ch".into(),
            source: None,
            kind: Kind::MovingHead,
            channel_count: 14,
            channels,
            pan: Some(Axis {
                coarse: 1,
                fine: Some(2),
                range_deg: 540.0,
            }),
            tilt: Some(Axis {
                coarse: 3,
                fine: Some(4),
                range_deg: 270.0,
            }),
            beam: Beam::default(),
            dark: vec![DarkValue {
                channel: 6,
                value: 0,
            }],
            program_ranges: vec![
                ProgramRange {
                    channel: 13,
                    min: 8,
                    max: 255,
                    kind: ProgramKind::Program,
                },
                ProgramRange {
                    channel: 14,
                    min: 150,
                    max: 255,
                    kind: ProgramKind::Reset,
                },
            ],
            parts: Vec::new(),
            calibration: Calibration::default(),
            motion: None,
            dimmer_response_ms: None,
        }
    }

    /// The Beamz MHL108 with a zoom range, by hand.
    fn beamz_with_zoom() -> Profile {
        let mut profile = moving_head_14ch();
        profile.id = id("beamz-mhl108-mkii-11ch");
        profile.channel_count = 11;
        profile.channels = vec![
            channel(1, Function::Pan),
            channel(2, Function::PanFine),
            channel(3, Function::Tilt),
            channel(4, Function::TiltFine),
            channel(5, Function::Dimmer),
            channel(6, Function::Red),
            channel(7, Function::Green),
            channel(8, Function::Blue),
            channel(9, Function::Macro),
            channel(10, Function::Strobe),
            channel(11, Function::Mode),
        ];
        profile.tilt = Some(Axis {
            coarse: 3,
            fine: Some(4),
            range_deg: 180.0,
        });
        profile.beam.angle_deg = AngleRange {
            min: 8.0,
            max: 30.0,
        };
        profile.dark = vec![DarkValue {
            channel: 5,
            value: 0,
        }];
        profile.program_ranges = vec![ProgramRange {
            channel: 9,
            min: 1,
            max: 255,
            kind: ProgramKind::Movement,
        }];
        profile
    }

    /// The light bar with derby and spot cells, by hand.
    fn light_bar() -> Profile {
        let mut profile = moving_head_14ch();
        profile.id = id("eurolite-kls-120-fx-21ch");
        profile.kind = Kind::LightBar;
        profile.channel_count = 21;
        profile.channels = vec![channel(1, Function::Dimmer)];
        profile.pan = None;
        profile.tilt = None;
        profile.dark = vec![DarkValue {
            channel: 1,
            value: 0,
        }];
        profile.program_ranges = vec![ProgramRange {
            channel: 21,
            min: 10,
            max: 255,
            kind: ProgramKind::Program,
        }];
        profile.parts = vec![
            Part {
                id: id("derby1"),
                label: "Derby 1".into(),
                kind: PartKind::Derby,
                channels: BTreeMap::from([(Function::Red, 12), (Function::Strobe, 11)]),
                position: -1,
            },
            Part {
                id: id("spot1"),
                label: "Spot 1".into(),
                kind: PartKind::Spot,
                channels: BTreeMap::from([(Function::Red, 3), (Function::Green, 4)]),
                position: 0,
            },
        ];
        profile
    }

    #[test]
    fn profiles_in_use_have_no_problems() {
        for profile in [moving_head_14ch(), beamz_with_zoom(), light_bar()] {
            assert_eq!(profile.check(), Vec::new(), "{}", profile.id);
        }
    }

    #[test]
    fn moving_head_has_fine_channels_and_ranges() {
        let profile = moving_head_14ch();
        let pan = profile.pan.unwrap();
        let tilt = profile.tilt.unwrap();
        assert_eq!((pan.coarse, pan.fine, pan.range_deg), (1, Some(2), 540.0));
        assert_eq!(
            (tilt.coarse, tilt.fine, tilt.range_deg),
            (3, Some(4), 270.0)
        );
    }

    #[test]
    fn shared_channel_has_a_range_per_function() {
        let profile = moving_head_14ch();
        let shared = profile.channels.iter().find(|c| c.number == 6).unwrap();
        let functions: Vec<_> = shared.ranges.iter().map(|r| r.function).collect();
        assert_eq!(functions, [Some(Function::Dimmer), Some(Function::Strobe)]);
    }

    #[test]
    fn beam_defaults_to_25_degree_cone_with_5_degree_margin() {
        let mut json = serde_json::to_value(moving_head_14ch()).unwrap();
        json.as_object_mut().unwrap().remove("beam");
        let profile: Profile = serde_json::from_value(json).unwrap();
        assert_eq!(profile.beam.shape, BeamShape::Cone);
        assert_eq!(
            (profile.beam.angle_deg.min, profile.beam.angle_deg.max),
            (25.0, 25.0)
        );
        assert_eq!(profile.beam.margin_deg, 5.0);
    }

    #[test]
    fn zoom_gives_an_angle_range() {
        let beam = beamz_with_zoom().beam;
        assert_eq!((beam.angle_deg.min, beam.angle_deg.max), (8.0, 30.0));
    }

    #[test]
    fn dark_values_and_program_ranges_are_stated() {
        let profile = moving_head_14ch();
        assert_eq!(
            profile.dark,
            [DarkValue {
                channel: 6,
                value: 0
            }]
        );
        let kinds: Vec<_> = profile.program_ranges.iter().map(|r| r.kind).collect();
        assert_eq!(kinds, [ProgramKind::Program, ProgramKind::Reset]);
        assert_eq!(
            beamz_with_zoom().program_ranges[0].kind,
            ProgramKind::Movement
        );
    }

    #[test]
    fn light_bar_has_derby_and_spot_parts() {
        let parts = light_bar().parts;
        assert_eq!(parts[0].kind, PartKind::Derby);
        assert_eq!(parts[0].channels[&Function::Red], 12);
        assert_eq!(parts[1].kind, PartKind::Spot);
    }

    #[test]
    fn unknown_field_is_refused() {
        let mut json = serde_json::to_value(moving_head_14ch()).unwrap();
        json.as_object_mut()
            .unwrap()
            .insert("extra".into(), 1.into());
        assert!(serde_json::from_value::<Profile>(json).is_err());
    }

    fn reasons(profile: &Profile) -> Vec<String> {
        let problems = profile.check();
        assert!(problems.iter().all(Problem::is_error));
        problems.into_iter().map(|p| p.reason).collect()
    }

    #[test]
    fn safety_faulty_profile_values_are_errors() {
        let cases: Vec<Case> = vec![
            ("outside 1 to 14", Box::new(|p| p.channels[0].number = 15)),
            ("listed twice", Box::new(|p| p.channels[1].number = 1)),
            ("overlap", Box::new(|p| p.channels[5].ranges[1].min = 100)),
            (
                "min <= max <= 255",
                Box::new(|p| p.channels[5].ranges[1].max = 300),
            ),
            ("default 256", Box::new(|p| p.channels[0].default = 256)),
            ("beam angle", Box::new(|p| p.beam.angle_deg.min = 0.0)),
            ("beam angle", Box::new(|p| p.beam.angle_deg.max = 181.0)),
            ("beam margin", Box::new(|p| p.beam.margin_deg = -1.0)),
            ("beam margin", Box::new(|p| p.beam.margin_deg = 46.0)),
            ("no dark values", Box::new(|p| p.dark.clear())),
            ("dark value", Box::new(|p| p.dark[0].value = 256)),
            ("program range", Box::new(|p| p.program_ranges[0].min = 256)),
            (
                "pan range",
                Box::new(|p| p.pan.as_mut().unwrap().range_deg = 0.0),
            ),
            (
                "tilt channel 20",
                Box::new(|p| p.tilt.as_mut().unwrap().fine = Some(20)),
            ),
            ("channel count", Box::new(|p| p.channel_count = 0)),
            ("name has 0", Box::new(|p| p.name.clear())),
        ];
        for (expected, change) in cases {
            let mut profile = moving_head_14ch();
            change(&mut profile);
            let found = reasons(&profile);
            assert!(
                found.iter().any(|r| r.contains(expected)),
                "{expected}: {found:?}"
            );
        }
    }

    #[test]
    fn safety_part_outside_profile_is_an_error() {
        let mut profile = light_bar();
        profile.parts[0].channels.insert(Function::Blue, 22);
        assert!(reasons(&profile).iter().any(|r| r.contains("part derby1")));
    }

    #[test]
    fn many_overlapping_ranges_give_one_problem_each_quickly() {
        let mut profile = moving_head_14ch();
        profile.channels[5].ranges = (0..50_000)
            .map(|i| NamedRange {
                label: format!("r{i}"),
                function: None,
                min: 0,
                max: 255,
            })
            .collect();
        let start = std::time::Instant::now();
        let found = reasons(&profile);
        let overlaps = found.iter().filter(|r| r.contains("overlap")).count();
        assert_eq!(overlaps, 49_999);
        assert!(start.elapsed().as_secs() < 60, "{:?}", start.elapsed());
    }

    #[test]
    fn a_long_label_is_cut_in_overlap_reasons() {
        let mut profile = moving_head_14ch();
        let mut ranges = vec![NamedRange {
            label: "x".repeat(100_000),
            function: None,
            min: 0,
            max: 255,
        }];
        ranges.extend((0..1_000).map(|_| NamedRange {
            label: String::new(),
            function: None,
            min: 1,
            max: 1,
        }));
        profile.channels[5].ranges = ranges;
        let total: usize = reasons(&profile).iter().map(String::len).sum();
        assert!(total < 1_000_000, "{total} bytes of reasons");
    }

    #[test]
    fn safety_a_pan_or_tilt_channel_without_a_range_is_an_error() {
        let mut profile = moving_head_14ch();
        profile.pan = None;
        assert!(
            reasons(&profile)
                .iter()
                .any(|r| r.contains("pan channel without"))
        );
        let mut profile = moving_head_14ch();
        profile.tilt = None;
        assert!(
            reasons(&profile)
                .iter()
                .any(|r| r.contains("tilt channel without"))
        );
    }
}
