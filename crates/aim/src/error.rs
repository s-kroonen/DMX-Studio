//! What can go wrong in the aim maths (data-model.md AimError).

/// Why a point is out of reach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// No tilt within the tilt range points at it.
    OutsideTiltRange,
    /// A tilt reaches it, but no pan within the pan range does.
    OutsidePanRange,
    /// The point is closer than 1 mm to the head: there is no direction.
    AtHead,
}

impl std::fmt::Display for Reason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::OutsideTiltRange => "outside the tilt range",
            Self::OutsidePanRange => "outside the pan range",
            Self::AtHead => "at the head itself",
        })
    }
}

/// An error of the aim maths. Never replaced by a clamped or nearest result.
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum AimError {
    /// The point cannot be reached; no pan or tilt is returned (FR-004).
    #[error("the point is out of reach: {reason}")]
    Unreachable {
        /// Why.
        reason: Reason,
    },
    /// An input is not usable (FR-010). For a fixture or profile with errors, `value` is the
    /// number of errors.
    #[error("{what} is invalid: {value}")]
    Invalid {
        /// Which input.
        what: &'static str,
        /// Its value.
        value: f64,
    },
    /// The head lacks pan or tilt, so it cannot be aimed.
    #[error("the head has no pan and tilt to aim with")]
    NoPanTilt,
}

/// Refuses a value that is not a finite number.
pub(crate) fn finite(what: &'static str, value: f64) -> Result<f64, AimError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(AimError::Invalid { what, value })
    }
}
