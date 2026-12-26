use std::sync::Arc;

use crate::mixer::WeatherMixKeyframe;
use crate::weather::WeatherDescriptor;

/// A keyframe of a playing weather, at its own time or where an effect moved it.
#[derive(Clone, Debug, PartialEq)]
pub struct WeatherPlayedKeyframe {
  /// Seconds since midnight.
  pub time: f32,
  pub descriptor: Arc<WeatherDescriptor>,
}

impl WeatherPlayedKeyframe {
  /// Creates a keyframe at its own time.
  pub fn of(descriptor: Arc<WeatherDescriptor>) -> Self {
    Self {
      time: descriptor.time as f32,
      descriptor,
    }
  }

  /// Returns the same keyframe moved to another time.
  pub fn at(&self, time: f32) -> Self {
    Self {
      time,
      descriptor: Arc::clone(&self.descriptor),
    }
  }

  /// Returns the keyframe as a mix takes it.
  pub fn as_mixed(&self) -> WeatherMixKeyframe<'_> {
    WeatherMixKeyframe {
      time: self.time,
      descriptor: &self.descriptor,
    }
  }
}
