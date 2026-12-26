use std::time::Duration;

use xrf_engine_target::XrayEngine;
use xrf_math::EPS_L;

use crate::contract::sound::world_sound_kind::WorldSoundKind;
use crate::host::sound::world_sound::WorldSound;
use crate::sound::emitters::sound_emitters::SoundEmitters;
use crate::sound::emitters::sound_play::SoundPlay;
use crate::sound::weather::rain_frame::RainFrame;

/// Rain loop `ambient\rain`, played as in `CEffect_Rain`.
///
/// It starts once the rain factor rises above `EPS_L` and stops at once when it falls back. It plays at the level's
/// origin over a range, and its volume is the factor scaled by the smoothed openness at the camera.
///
/// On the vanilla engine the factor is the rain density, raised to at least 0.1 for the volume. On the extended engine
/// it is half density and half wind (only while it rains), the volume is kept between 0.1 and 1, and the range is
/// halved.
#[derive(Default)]
pub(crate) struct RainSound {
  emitter: Option<u64>,
  /// Openness at the camera, eased towards its hemi each frame, `hemi_factor`.
  hemi: f32,
}

impl RainSound {
  /// Advances the loop by a frame of `delta` to `now` in the sound's time.
  pub(crate) fn update(
    &mut self,
    emitters: &mut SoundEmitters,
    sound: Option<&WorldSound>,
    engine: XrayEngine,
    frame: RainFrame,
    delta: Duration,
    now: Duration,
  ) {
    let step: f32 = delta.as_secs_f32().clamp(0.001, 1.0);
    let hemi: f32 = frame.hemi.unwrap_or(1.0);

    self.hemi = self.hemi * (1.0 - step) + hemi * step;

    let factor: f32 = match engine {
      XrayEngine::Vanilla => frame.density,
      XrayEngine::Extended => {
        let wind: f32 = if frame.density > 0.0 { frame.wind_strength } else { 0.0 };

        frame.density * 0.5 + wind * 0.5
      }
    };

    if factor < EPS_L {
      if let Some(id) = self.emitter.take() {
        emitters.stop(id);
      }

      return;
    }

    let volume: f32 = match engine {
      XrayEngine::Vanilla => factor.max(0.1) * self.hemi,
      XrayEngine::Extended => (factor * self.hemi).clamp(0.1, 1.0),
    };

    match self.emitter {
      Some(id) => emitters.set_volume(id, volume),
      None => {
        let offset: f32 = match engine {
          XrayEngine::Vanilla => 40.0,
          XrayEngine::Extended => 20.0,
        };

        self.emitter = sound.and_then(|sound| {
          emitters.play(
            engine,
            SoundPlay {
              is_looped: true,
              volume,
              range: Some([offset, offset * 2.0]),
              ..SoundPlay::new(sound, WorldSoundKind::Rain, [0.0; 3], now)
            },
          )
        });
      }
    }
  }
}
