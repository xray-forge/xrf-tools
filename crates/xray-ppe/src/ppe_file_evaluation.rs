//! Evaluation of a post-process effect over time, as `CPostprocessAnimator::Process` plays it.

use std::time::Duration;

use xray_animation_envelope::{AnimationEnvelope, AnimationKey, AnimationPlayback};

use crate::ppe_color::PpeColor;
use crate::ppe_file::PpeFile;
use crate::ppe_refused_noise_granularity::PpeRefusedNoiseGranularity;
use crate::ppe_screen::PpeScreen;

/// Factor of a keyed noise fps, which the file stores in hundredths.
const NOISE_FPS_SCALE: f32 = 100.0;

impl PpeFile {
  /// Returns the screen `time` seconds into the effect, at full strength.
  ///
  /// Each colour is the identity's plus its own channels. A noise parameter without keys keeps the identity's value,
  /// and a keyed noise fps is multiplied by a hundred. The rest are their envelopes' values.
  pub fn evaluate(&self, time: f32) -> PpeScreen {
    let identity: PpeScreen = PpeScreen::IDENTITY;
    let color = |color: &PpeColor, identity: [f32; 3]| {
      let [red, green, blue] = color.evaluate(time);

      [identity[0] + red, identity[1] + green, identity[2] + blue]
    };
    let noise = |envelope: &AnimationEnvelope, identity: f32, scale: f32| {
      if envelope.keys.is_empty() {
        identity
      } else {
        envelope.evaluate(time) * scale
      }
    };

    PpeScreen {
      base_color: color(&self.base_color, identity.base_color),
      add_color: color(&self.add_color, identity.add_color),
      gray_color: color(&self.gray_color, identity.gray_color),
      gray_value: self.gray_value.evaluate(time),
      blur: self.blur.evaluate(time),
      duality_horizontal: self.duality_horizontal.evaluate(time),
      duality_vertical: self.duality_vertical.evaluate(time),
      noise_intensity: noise(&self.noise_intensity, identity.noise_intensity, 1.0),
      noise_granularity: noise(&self.noise_granularity, identity.noise_granularity, 1.0),
      noise_fps: noise(&self.noise_fps, identity.noise_fps, NOISE_FPS_SCALE),
      color_map_influence: self
        .color_map
        .as_ref()
        .map_or(0.0, |color_map| color_map.influence.evaluate(time)),
    }
  }

  /// Returns the effect time in seconds at `elapsed` after the start, counted from zero rather than from the first key.
  ///
  /// Past [`Self::get_length_seconds`] a looped (cyclic) effect starts again by whole lengths, unless its length is
  /// zero. One played once runs on, its envelopes' behaviours deciding the values, until its effector ends.
  pub fn get_played_time(&self, elapsed: Duration, playback: AnimationPlayback) -> f32 {
    let Some(period) = Duration::try_from_secs_f32(self.get_length_seconds())
      .ok()
      .filter(|period| !period.is_zero())
    else {
      return elapsed.as_secs_f32();
    };

    match playback {
      AnimationPlayback::Looped if elapsed > period => {
        Duration::from_nanos((elapsed.as_nanos() % period.as_nanos()) as u64).as_secs_f32()
      }
      AnimationPlayback::Looped | AnimationPlayback::Once => elapsed.as_secs_f32(),
    }
  }

  /// Finds the first time the noise granularity is zero or below, where `CPostprocessAnimator::Process` stops the game
  /// with `R_ASSERT3`.
  ///
  /// It does so at any effector factor, since `SPPInfo::lerp` copies the noise rather than fading it. The search covers
  /// zero to the effect's length and samples each key, the middle of each span, and both ends. A granularity without
  /// keys keeps the identity's and is never refused.
  pub fn find_refused_noise_granularity(&self) -> Option<PpeRefusedNoiseGranularity> {
    let keys: &[AnimationKey] = &self.noise_granularity.keys;

    if keys.is_empty() {
      return None;
    }

    let length: f32 = self.get_length_seconds();
    let mut times: Vec<f32> = keys
      .windows(2)
      .map(|span| f32::midpoint(span[0].time, span[1].time))
      .chain(keys.iter().map(|key| key.time))
      .chain([0.0, length])
      .filter(|time| (0.0..=length).contains(time))
      .collect();

    times.sort_by(f32::total_cmp);

    times
      .into_iter()
      .map(|time| PpeRefusedNoiseGranularity {
        time,
        // It has keys, as checked above, so the envelope's value is the one `evaluate` gives.
        granularity: self.noise_granularity.evaluate(time),
      })
      .find(|refused| refused.granularity <= 0.0)
  }
}
