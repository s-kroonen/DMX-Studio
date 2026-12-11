//! The frame time in the title bar, switched on from the View menu (SC-005).

/// Frames in the average.
const FRAMES: usize = 30;

/// The time between the last frames, in seconds.
#[derive(Debug, Default)]
pub(crate) struct FrameTimes {
    seconds: [f32; FRAMES],
    next: usize,
    count: usize,
}

impl FrameTimes {
    /// Adds the time since the frame before; a time of zero or less is no frame.
    pub(crate) fn record(&mut self, seconds: f32) {
        if seconds.is_finite() && seconds > 0.0 {
            self.seconds[self.next] = seconds;
            self.next = (self.next + 1) % FRAMES;
            self.count = (self.count + 1).min(FRAMES);
        }
    }

    /// "16.7 ms, 60 fps" over the last frames; "– fps" before the first frame.
    pub(crate) fn label(&self) -> String {
        if self.count == 0 {
            return "– fps".to_owned();
        }
        let total: f32 = self.seconds[..self.count].iter().sum();
        let average = total / self.count as f32;
        format!("{:.1} ms, {:.0} fps", average * 1000.0, 1.0 / average)
    }
}

#[cfg(test)]
mod tests {
    use super::FrameTimes;

    #[test]
    fn no_frame_has_no_number() {
        assert_eq!(FrameTimes::default().label(), "– fps");
    }

    #[test]
    fn average_of_the_last_frames() {
        let mut times = FrameTimes::default();
        for _ in 0..100 {
            times.record(0.1);
        }
        for _ in 0..30 {
            times.record(1.0 / 60.0);
        }
        assert_eq!(times.label(), "16.7 ms, 60 fps");
    }

    #[test]
    fn zero_and_broken_times_are_left_out() {
        let mut times = FrameTimes::default();
        times.record(0.0);
        times.record(f32::NAN);
        times.record(-1.0);
        times.record(0.02);
        assert_eq!(times.label(), "20.0 ms, 50 fps");
    }
}
