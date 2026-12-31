//! The output loop: the latest request through the check to the output, and every fault into
//! blackout at the venue's stage (FR-021 to FR-023, research R-10).

use safety::{Millis, Request, SafetyCheck, Stage, Trigger};

use crate::{Output, OutputError};

/// A source silent this long counts as stopped: the heartbeat start value of ADR 0003.
pub const SOURCE_TIMEOUT_MS: Millis = 250;

/// Owns the check and an output; each tick checks the latest request and sends it.
#[derive(Debug)]
pub struct OutputLoop<O: Output> {
    check: SafetyCheck,
    output: O,
    latest: Request,
    last_request: Option<Millis>,
    source_timeout: Millis,
    /// The source counts as stopped; the next request lifts a normal blackout it caused.
    stopped: bool,
    /// The device command went out for the active hard blackout.
    device_blackout_sent: bool,
}

impl<O: Output> OutputLoop<O> {
    /// A loop with no request yet: until the first request it sends normal blackout, which
    /// that request lifts.
    pub fn new(check: SafetyCheck, output: O) -> Self {
        Self {
            check,
            output,
            latest: Request::new(),
            last_request: None,
            source_timeout: SOURCE_TIMEOUT_MS,
            stopped: false,
            device_blackout_sent: false,
        }
    }

    /// The latest request of a source; the next tick checks and sends it. Within one update the
    /// later request wins. A request after a stopped source lifts a normal blackout that the
    /// stop caused (FR-023).
    pub fn request(&mut self, request: &Request, now: Millis) {
        self.latest = *request;
        self.last_request = Some(now);
        if self.stopped {
            self.stopped = false;
            self.check.source_returned();
        }
    }

    /// The source stopped, told by the caller or found by the 250 ms rule of
    /// [`OutputLoop::tick`]: latches blackout at `stage`, and the next tick sends it. The next
    /// request lifts it only when it is a normal blackout that a stopped source alone caused
    /// (FR-023).
    pub fn source_stopped(&mut self, stage: Stage, now: Millis) {
        self.stopped = true;
        self.check.blackout(stage, Trigger::SourceStopped, now);
    }

    /// One update: check the latest request, send it, and the fault rules of FR-022. A send
    /// error or a disconnect latches blackout at the venue's fault stage; the next tick sends
    /// the blackout frame, and retries every tick until it goes out. After a hard blackout frame
    /// the device blackout command follows.
    pub fn tick(&mut self, now: Millis) -> Result<(), OutputError> {
        let silent = self
            .last_request
            .is_none_or(|at| now.saturating_sub(at) >= self.source_timeout);
        if silent && !self.stopped {
            // Before the first request nothing has stopped yet: normal blackout, lifted by it.
            let stage = if self.last_request.is_some() {
                self.check.fault_stage()
            } else {
                Stage::Normal
            };
            self.source_stopped(stage, now);
        } else if self.stopped && self.check.blackout_stage().is_none() {
            // Released while the source is still stopped: its last request never lights again
            // (DMX-46).
            self.source_stopped(Stage::Normal, now);
        }
        let (frame, _) = self.check.check(&self.latest, now);
        if let Err(error) = self.output.send(frame, now) {
            let stage = self.check.fault_stage();
            self.check.blackout(stage, Trigger::OutputFault, now);
            return Err(error);
        }
        // The device command follows the first hard blackout frame that went out, whoever
        // asked for the blackout.
        if self.check.blackout_stage() != Some(Stage::Hard) {
            self.device_blackout_sent = false;
        } else if !self.device_blackout_sent {
            if let Err(error) = self.output.device_blackout(now) {
                let stage = self.check.fault_stage();
                self.check.blackout(stage, Trigger::OutputFault, now);
                return Err(error);
            }
            self.device_blackout_sent = true;
        }
        Ok(())
    }

    /// The check, for blackout, release and zone protection from the operator.
    pub fn check(&mut self) -> &mut SafetyCheck {
        &mut self.check
    }

    /// The output.
    pub fn output(&self) -> &O {
        &self.output
    }

    /// The output, to change its mode in tests.
    pub fn output_mut(&mut self) -> &mut O {
        &mut self.output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Simulator;

    #[test]
    fn later_request_in_one_update_wins() {
        let venue = venue::Venue::build(venue::VenueParts {
            id: venue::Id::new("v").unwrap(),
            name: "v".into(),
            profiles: Vec::new(),
            fixtures: Vec::new(),
            groups: Vec::new(),
            room: None,
            zones: Some(Vec::new()),
            safety: venue::SafetySettings::default(),
        });
        let mut output = OutputLoop::new(SafetyCheck::new(&venue), Simulator::new());
        let mut first = Request::new();
        first.set(1, 10);
        let mut second = Request::new();
        second.set(1, 20);
        output.request(&first, 0);
        output.request(&second, 5);
        output.tick(10).unwrap();
        // Slot 1 belongs to no fixture, so 0 goes out; the check saw the later request.
        assert_eq!(output.output().last_frame().unwrap()[0], 0);
        assert_eq!(output.latest.get(1), Some(20));
    }
}
