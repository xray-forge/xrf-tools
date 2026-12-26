use crate::mixer::WeatherMixer;
use crate::playback::weather_played_keyframe::WeatherPlayedKeyframe;

/// The two keyframes the engine blends, `Current[0]` and `Current[1]`, kept from frame to frame.
///
/// The pair moves on only once the clock passes its second keyframe, taking the next from the weather playing then. A
/// changed weather therefore blends in over the rest of the span, as with `SetWeather(name, false)`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WeatherPair {
  pair: Option<[WeatherPlayedKeyframe; 2]>,
}

impl WeatherPair {
  /// Returns the pair, or `None` before one is selected.
  pub fn get(&self) -> Option<&[WeatherPlayedKeyframe; 2]> {
    self.pair.as_ref()
  }

  /// Selects the keyframes around the time, ignoring the current pair, as `SelectEnvs` does on a forced start. The
  /// keyframes must be sorted by time.
  pub fn force(&mut self, keyframes: &[WeatherPlayedKeyframe], time: f32) {
    self.pair = WeatherMixer::select_by(keyframes, |keyframe| keyframe.time, time)
      .map(|[from, to]| [keyframes[from].clone(), keyframes[to].clone()]);
  }

  /// Replaces the pair, as `StopWFX` does to give the cycle its keyframes back.
  pub fn set(&mut self, pair: [WeatherPlayedKeyframe; 2]) {
    self.pair = Some(pair);
  }

  /// Clears the pair, so that the next advance selects afresh.
  pub fn reset(&mut self) {
    self.pair = None;
  }

  /// Moves the pair on once the time is past its second keyframe, as `SelectEnvs` does after its start.
  ///
  /// The second keyframe becomes the first, and the next one is the first at or after the time. For a pair across
  /// midnight, only a time between the two is past the second.
  pub fn advance(&mut self, keyframes: &[WeatherPlayedKeyframe], time: f32) {
    let Some([from, to]) = &self.pair else {
      return self.force(keyframes, time);
    };
    let is_past: bool = if from.time > to.time {
      time > to.time && time < from.time
    } else {
      time > to.time
    };

    if is_past {
      let next: WeatherPlayedKeyframe = Self::select_next(keyframes, time).unwrap_or(to).clone();

      self.pair = Some([to.clone(), next]);
    }
  }

  /// Returns the first keyframe at or after a time, or the first of the day past the last, as `SelectEnv` does.
  pub fn select_next(keyframes: &[WeatherPlayedKeyframe], time: f32) -> Option<&WeatherPlayedKeyframe> {
    keyframes
      .iter()
      .find(|keyframe| keyframe.time >= time)
      .or(keyframes.first())
  }
}
