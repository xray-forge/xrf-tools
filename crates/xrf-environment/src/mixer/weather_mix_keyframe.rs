use crate::weather::WeatherDescriptor;

/// A keyframe and its time of day in a mix; an effect moves it off its own time.
#[derive(Clone, Copy, Debug)]
pub struct WeatherMixKeyframe<'a> {
  /// Seconds since midnight.
  pub time: f32,
  pub descriptor: &'a WeatherDescriptor,
}

impl<'a> WeatherMixKeyframe<'a> {
  /// Creates a keyframe at its own time.
  pub fn of(descriptor: &'a WeatherDescriptor) -> Self {
    Self {
      time: descriptor.time as f32,
      descriptor,
    }
  }
}
