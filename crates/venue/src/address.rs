use std::fmt;

/// The number of channels in one universe.
const CHANNELS: u16 = 512;

/// A DMX address: a universe and a channel from 1 to 512. No other channel can exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Address {
    universe: u16,
    channel: u16,
}

/// The reason an address is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressError {
    /// Universes count from 1.
    Universe,
    /// The channel is outside 1 to 512.
    Channel(u16),
}

impl Address {
    /// Creates an address, or refuses it with the reason.
    pub fn new(universe: u16, channel: u16) -> Result<Self, AddressError> {
        if universe == 0 {
            return Err(AddressError::Universe);
        }
        if channel == 0 || channel > CHANNELS {
            return Err(AddressError::Channel(channel));
        }
        Ok(Self { universe, channel })
    }

    /// The universe, from 1.
    pub fn universe(self) -> u16 {
        self.universe
    }

    /// The channel, from 1 to 512.
    pub fn channel(self) -> u16 {
        self.channel
    }
}

impl fmt::Display for AddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Universe => write!(f, "universe 0 does not exist: universes count from 1"),
            Self::Channel(channel) => write!(f, "channel {channel} is outside 1 to {CHANNELS}"),
        }
    }
}

impl std::error::Error for AddressError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_universe_and_channel() {
        let address = Address::new(2, 512).unwrap();
        assert_eq!((address.universe(), address.channel()), (2, 512));
    }

    #[test]
    fn safety_only_channels_1_to_512_exist() {
        for channel in 0..=u16::MAX {
            let allowed = (1..=512).contains(&channel);
            assert_eq!(Address::new(1, channel).is_ok(), allowed, "{channel}");
        }
    }

    #[test]
    fn refuses_universe_zero() {
        assert_eq!(Address::new(0, 1), Err(AddressError::Universe));
    }

    #[test]
    fn errors_name_the_reason() {
        assert_eq!(
            AddressError::Channel(513).to_string(),
            "channel 513 is outside 1 to 512"
        );
        assert!(AddressError::Universe.to_string().contains("universe 0"));
    }
}
