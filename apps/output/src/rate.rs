//! The rate rule: tick times in, the period in use out (FR-012, research R-5).

/// How many ticks the rule looks back.
const TICKS: usize = 8;

/// The longest period in use, in microseconds: 1 Hz.
pub const MAX_PERIOD_US: u32 = 1_000_000;

/// The period of the highest rate, 44 Hz, in microseconds. The host computes at its own rate; a
/// slower one makes the ticks slower by itself, because a tick follows a request.
pub const MIN_PERIOD_US: u32 = 1_000_000 / 44;

/// Raises the period in use at once when ticks take long and lowers it slowly afterwards.
#[derive(Debug, Clone)]
pub struct RateRule {
    setting: u32,
    period: u32,
    ticks: [u32; TICKS],
    next: usize,
    /// When the rule last ran.
    last: Option<u64>,
}

impl RateRule {
    /// A rule for a setting in microseconds, at most [`MAX_PERIOD_US`].
    pub fn new(setting_us: u32) -> Self {
        let setting = setting_us.min(MAX_PERIOD_US);
        Self {
            setting,
            period: setting,
            ticks: [0; TICKS],
            next: 0,
            last: None,
        }
    }

    /// The period in use, in microseconds.
    pub fn period(&self) -> u32 {
        self.period
    }

    /// Takes the time of a tick that ended at `now` and gives the period in use, both in
    /// microseconds: 1.1 times the longest of the last 8 ticks, between the setting and 1 s; a
    /// longer one at once, a shorter one by at most 10 % per second.
    pub fn record(&mut self, now: u64, tick: u32) -> u32 {
        self.ticks[self.next] = tick;
        self.next = (self.next + 1) % TICKS;
        let longest = self.ticks.iter().copied().max().unwrap_or(0);
        let target = u64::from(longest) * 11 / 10;
        let target = u32::try_from(target)
            .unwrap_or(MAX_PERIOD_US)
            .clamp(self.setting, MAX_PERIOD_US);
        let passed = self.last.map_or(0, |last| now.saturating_sub(last));
        self.last = Some(now.max(self.last.unwrap_or(0)));
        let lower = u64::from(self.period) * passed.min(1_000_000) / 10_000_000;
        let lowest = self.period - u32::try_from(lower).unwrap_or(0);
        self.period = target.max(lowest);
        self.period
    }
}
