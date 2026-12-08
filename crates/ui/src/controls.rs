//! Blackout and zone protection as state the engine reads (FR-016, research R-8).

/// The safety controls of the shell. The UI holds no rule that acts on them; the engine (DMX-15)
/// reads them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Controls {
    /// All output dark.
    pub blackout: bool,
    /// Zones limit where beams may go.
    pub zone_protection: bool,
}

impl Default for Controls {
    /// The state at every start: no blackout, zone protection on (FR-015).
    fn default() -> Self {
        Self {
            blackout: false,
            zone_protection: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Controls;

    #[test]
    fn safety_start_state_has_zone_protection_on() {
        let controls = Controls::default();
        assert!(controls.zone_protection);
        assert!(!controls.blackout);
    }
}
