//! Blackout stages and the latch (FR-020 to FR-023, research R-10).

/// A blackout stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    /// Dimmer, shutter and program channels to their off values; every other channel held.
    Normal,
    /// Every channel 0, except dimmer and shutter channels whose dark value is not 0, then the
    /// device blackout command.
    Hard,
}

impl From<venue::BlackoutStage> for Stage {
    fn from(stage: venue::BlackoutStage) -> Self {
        match stage {
            venue::BlackoutStage::Normal => Self::Normal,
            venue::BlackoutStage::Hard => Self::Hard,
        }
    }
}

/// Why blackout started; it decides how blackout ends (FR-023).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    /// A person asked for it.
    Operator,
    /// The output failed or the device disconnected.
    OutputFault,
    /// The request source stopped.
    SourceStopped,
}

/// An active blackout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Latch {
    pub stage: Stage,
    pub trigger: Trigger,
}

impl Latch {
    /// The latch after another blackout: the stronger stage wins, and a blackout that only a
    /// stopped source caused stays one only while every cause is a stopped source.
    pub fn merge(old: Option<Self>, stage: Stage, trigger: Trigger) -> Self {
        match old {
            None => Self { stage, trigger },
            Some(old) => Self {
                stage: old.stage.max(stage),
                trigger: if old.trigger == Trigger::SourceStopped {
                    trigger
                } else {
                    old.trigger
                },
            },
        }
    }

    /// True when requests coming back end this blackout by themselves: normal blackout caused
    /// only by a stopped source (owner, 2026-12-08).
    pub fn lifts_when_requests_return(self) -> bool {
        self.stage == Stage::Normal && self.trigger == Trigger::SourceStopped
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stronger_stage_and_operator_cause_win() {
        let normal = Latch::merge(None, Stage::Normal, Trigger::SourceStopped);
        assert!(normal.lifts_when_requests_return());
        let hard = Latch::merge(Some(normal), Stage::Hard, Trigger::SourceStopped);
        assert_eq!(hard.stage, Stage::Hard);
        assert!(!hard.lifts_when_requests_return());
        let fault = Latch::merge(Some(normal), Stage::Normal, Trigger::OutputFault);
        assert!(!fault.lifts_when_requests_return());
        let again = Latch::merge(Some(fault), Stage::Normal, Trigger::SourceStopped);
        assert_eq!(again.trigger, Trigger::OutputFault);
    }
}
