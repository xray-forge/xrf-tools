use xrf_audio_scene::AudioSceneEmitter;

use crate::acoustics::distance_curve::DistanceCurve;
use crate::scene::render::emitter_culling::EmitterCulling;

/// Loudness below which a sound gets no voice.
const CULL: f32 = 0.01;

/// Priority factor of a 2D sound over a spatial one of the same loudness, so music and the weather's 2D sounds keep
/// their voices in a crowd of spatial sounds.
const PRIORITY_2D: f32 = 100.0;

/// Loudness of an emitter, the same for every engine profile, which also sets its priority for a voice.
///
/// It is the emitter's volume, the distance curve of a spatial sound, and a fade in and out over a tenth of a second.
/// Walls and rooms belong to the acoustics.
#[derive(Clone, Copy, Debug)]
pub(crate) struct EmitterLoudness {
  fade: f32,
}

impl EmitterLoudness {
  /// Creates a loudness that is fully faded in.
  pub(crate) fn start() -> Self {
    Self { fade: 1.0 }
  }

  /// Advances the fade by `seconds`, fading out while `is_stopping` or too quiet to hear. `distance` is the listener's
  /// distance in metres, `None` for a 2D sound.
  pub(crate) fn update(
    &mut self,
    emitter: &AudioSceneEmitter,
    distance: Option<f32>,
    seconds: f32,
    is_stopping: bool,
  ) -> EmitterCulling {
    if distance.is_some_and(|distance| distance > emitter.max_distance) {
      self.fade = 0.0;

      return EmitterCulling {
        is_audible: false,
        priority: 0.0,
      };
    }

    let heard: f32 = Self::get_volume(emitter) * Self::get_attenuation(emitter, distance);
    let step: f32 = seconds * 10.0;

    self.fade = (self.fade + if is_stopping || heard < CULL { -step } else { step }).clamp(0.0, 1.0);

    let loudness: f32 = heard * self.fade;

    EmitterCulling {
      is_audible: loudness >= CULL,
      priority: if distance.is_none() {
        loudness * PRIORITY_2D
      } else {
        loudness
      },
    }
  }

  /// Returns whether the emitter has faded out, when a stopping one releases its sound.
  pub(crate) fn is_faded(&self) -> bool {
    self.fade <= 0.0
  }

  /// Returns the emitter's volume times its fade, before distance.
  pub(crate) fn get_gain(&self, emitter: &AudioSceneEmitter) -> f32 {
    Self::get_volume(emitter) * self.fade
  }

  /// Returns the gain of the distance curve for a spatial sound `distance` metres away, or 1 for a 2D one.
  pub(crate) fn get_attenuation(emitter: &AudioSceneEmitter, distance: Option<f32>) -> f32 {
    distance.map_or(1.0, |distance| {
      DistanceCurve::get_attenuation(emitter.min_distance, emitter.max_distance, distance)
    })
  }

  fn get_volume(emitter: &AudioSceneEmitter) -> f32 {
    (emitter.base_volume * emitter.volume).max(0.0)
  }
}
