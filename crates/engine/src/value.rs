//! Functions, their value ranges and the split of 16-bit pan and tilt (FR-002, FR-004).

use venue::Profile;

use crate::mode::Refused;

/// What a live value sets. `Pan` and `Tilt` take 0 to 65535, every other function 0 to 255.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Function {
    Dimmer,
    Shutter,
    Strobe,
    Red,
    Green,
    Blue,
    White,
    Amber,
    Uv,
    ColorWheel,
    Pan,
    Tilt,
    /// Any other function of a profile channel. The fine channels are set with `Pan` and `Tilt`.
    Other(venue::Function),
    /// A custom channel by its label.
    Custom(String),
    /// A channel by its number within the profile, from 1.
    Channel(u16),
}

/// A function in the one form the layers compare: `Other(Dimmer)` is `Dimmer`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Key {
    Pan,
    Tilt,
    Function(venue::Function),
    Custom(String),
    Channel(u16),
}

impl Function {
    /// The highest value.
    pub fn max(&self) -> u16 {
        match self {
            Self::Pan | Self::Tilt | Self::Other(venue::Function::Pan | venue::Function::Tilt) => {
                u16::MAX
            }
            _ => 255,
        }
    }

    pub(crate) fn key(&self) -> Result<Key, Refused> {
        use venue::Function as V;
        let function = match self {
            Self::Pan | Self::Other(V::Pan) => return Ok(Key::Pan),
            Self::Tilt | Self::Other(V::Tilt) => return Ok(Key::Tilt),
            Self::Custom(label) if !label.is_empty() => return Ok(Key::Custom(label.clone())),
            Self::Channel(number @ 1..=512) => return Ok(Key::Channel(*number)),
            Self::Custom(_) | Self::Channel(_) | Self::Other(V::PanFine | V::TiltFine) => {
                return Err(Refused::NoSuchFunction(self.clone()));
            }
            Self::Dimmer => V::Dimmer,
            Self::Shutter => V::Shutter,
            Self::Strobe => V::Strobe,
            Self::Red => V::Red,
            Self::Green => V::Green,
            Self::Blue => V::Blue,
            Self::White => V::White,
            Self::Amber => V::Amber,
            Self::Uv => V::Uv,
            Self::ColorWheel => V::ColorWheel,
            Self::Other(other) => *other,
        };
        Ok(Key::Function(function))
    }
}

impl Key {
    /// Gives `put` every channel of the profile this function drives, with the channel's value;
    /// false when the profile has no such channel.
    pub(crate) fn channels(
        &self,
        profile: &Profile,
        value: u16,
        mut put: impl FnMut(u16, u8),
    ) -> bool {
        let axis = match self {
            Self::Pan => &profile.pan,
            Self::Tilt => &profile.tilt,
            _ => return self.plain_channels(profile, value, put),
        };
        let Some(axis) = axis else {
            return false;
        };
        let [high, low] = value.to_be_bytes();
        put(axis.coarse, high);
        if let Some(fine) = axis.fine {
            put(fine, low);
        }
        true
    }

    fn plain_channels(&self, profile: &Profile, value: u16, mut put: impl FnMut(u16, u8)) -> bool {
        let value = u8::try_from(value).unwrap_or(u8::MAX);
        let mut any = false;
        for channel in &profile.channels {
            let value = match self {
                Self::Function(function) => {
                    // A function that shares a channel has its own range there: the value
                    // spreads over that range and never reaches the neighbour's.
                    let range = channel
                        .ranges
                        .iter()
                        .find(|range| range.function == Some(*function));
                    match range {
                        Some(range) => Some(spread(value, range.min, range.max)),
                        None => (channel.function == *function).then_some(value),
                    }
                }
                Self::Custom(label) => {
                    let custom = channel.function == venue::Function::Custom;
                    (custom && channel.label == *label).then_some(value)
                }
                Self::Channel(number) => (channel.number == *number).then_some(value),
                Self::Pan | Self::Tilt => None,
            };
            if let Some(value) = value {
                put(channel.number, value);
                any = true;
            }
        }
        any
    }
}

/// 0 to 255 spread over `min` to `max`.
fn spread(value: u8, min: u16, max: u16) -> u8 {
    let width = u32::from(max.saturating_sub(min));
    let value = u32::from(min) + (u32::from(value) * width + 127) / 255;
    u8::try_from(value).unwrap_or(u8::MAX)
}
