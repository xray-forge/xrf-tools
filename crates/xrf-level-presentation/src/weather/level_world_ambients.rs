use std::time::Duration;

use xrf_collections::HashMap;
use xrf_engine_target::XrayEngine;
use xrf_environment::{
  AmbientEffect, AmbientEffectKey, AmbientKey, EnvironmentCatalog, EnvironmentValue, SoundChannel, SoundChannelKey,
};
use xrf_world::{WorldAmbient, WorldAmbientEffect, WorldSound, WorldSoundChannel, WorldWindBlast};

/// Conversion of level ambients and their effects for the world.
pub(crate) struct LevelWorldAmbients;

impl LevelWorldAmbients {
  /// Maximum wind blast ramp in seconds; longer or infinite configs clamp to it so they fit a `Duration`.
  const LONGEST_BLAST_RAMP: f32 = 3600.0;

  /// Reads every catalog ambient by name, preferring the section of `level` over the shared one.
  pub(crate) fn read_ambients(catalog: &EnvironmentCatalog, level: &str) -> HashMap<String, WorldAmbient> {
    catalog
      .ambients
      .iter()
      .filter_map(|shared| catalog.find_level_ambient(level, &shared.name))
      .map(|ambient| {
        let [least, most] = AmbientKey::get_effect_period(ambient, catalog.engine);

        (
          ambient.name.clone(),
          WorldAmbient {
            sound_channels: AmbientKey::list_channels(ambient, catalog.engine)
              .into_iter()
              .map(str::to_owned)
              .collect(),
            effects: ambient.get_list(AmbientKey::Effects).to_vec(),
            least_period: Self::floor_milliseconds(least),
            most_period: Self::floor_milliseconds(most),
          },
        )
      })
      .collect()
  }

  /// Reads every effect an ambient may play (`CEnvAmbient::create_effect`).
  pub(crate) fn read_effects(
    catalog: &EnvironmentCatalog,
    read_sound: &mut dyn FnMut(&str) -> WorldSound,
  ) -> HashMap<String, WorldAmbientEffect> {
    catalog
      .ambient_effects
      .iter()
      .map(|effect| {
        let sound: &str = effect.get_text(AmbientEffectKey::Sound, catalog.engine);
        let world: WorldAmbientEffect = WorldAmbientEffect {
          sound: (!sound.trim().is_empty()).then(|| read_sound(sound)),
          ..Self::read_effect(effect, catalog)
        };

        (effect.name.clone(), world)
      })
      .collect()
  }

  /// Reads every sound channel an ambient may play (`CEnvAmbient::SSndChannel::load`).
  pub(crate) fn read_channels(
    catalog: &EnvironmentCatalog,
    read_sound: &mut dyn FnMut(&str) -> WorldSound,
  ) -> HashMap<String, WorldSoundChannel> {
    catalog
      .sound_channels
      .iter()
      .map(|channel| {
        let world: WorldSoundChannel = WorldSoundChannel {
          sounds: channel
            .get_list(SoundChannelKey::Sounds)
            .iter()
            .map(|sound| read_sound(sound))
            .collect(),
          distance: Self::get_channel_distance(channel, catalog.engine),
          period: Self::get_channel_period(channel, catalog.engine),
        };

        (channel.name.clone(), world)
      })
      .collect()
  }

  /// Returns `m_sound_dist`, the minimum and maximum distance of a channel.
  ///
  /// The vanilla engine sorts `sound_dist` nearest first and lets each distance key override its end. Without
  /// `sound_dist`, and on other engines, only the two keys are read.
  fn get_channel_distance(channel: &SoundChannel, engine: XrayEngine) -> [f32; 2] {
    if engine == XrayEngine::Vanilla && channel.has(SoundChannelKey::SoundDist) {
      let [a, b] = channel.get_vector::<2>(SoundChannelKey::SoundDist, engine);
      let mut distance: [f32; 2] = [a.min(b), a.max(b)];

      if channel.has(SoundChannelKey::MinDistance) {
        distance[0] = channel.get_number(SoundChannelKey::MinDistance, engine);
      }

      if channel.has(SoundChannelKey::MaxDistance) {
        distance[1] = channel.get_number(SoundChannelKey::MaxDistance, engine);
      }

      return distance;
    }

    [
      channel.get_number(SoundChannelKey::MinDistance, engine),
      channel.get_number(SoundChannelKey::MaxDistance, engine),
    ]
  }

  /// Returns `m_sound_period` in milliseconds.
  ///
  /// The vanilla engine reads `sound_period` in seconds, as four values or as two for both halves, and lets
  /// `period0`..`period3` override each in seconds. Without `sound_period`, and on other engines, the four keys are in
  /// milliseconds.
  fn get_channel_period(channel: &SoundChannel, engine: XrayEngine) -> [u32; 4] {
    const KEYS: [SoundChannelKey; 4] = [
      SoundChannelKey::Period0,
      SoundChannelKey::Period1,
      SoundChannelKey::Period2,
      SoundChannelKey::Period3,
    ];
    let to_millis = |value: f64| value.max(0.0) as u32;
    let written: Option<&[f32]> = (engine == XrayEngine::Vanilla)
      .then(|| {
        channel
          .get(SoundChannelKey::SoundPeriod)
          .and_then(EnvironmentValue::as_vector)
      })
      .flatten();

    match written {
      Some(written) => {
        let seconds: [f32; 4] = match written {
          [least, most] => [*least, *most, *least, *most],
          _ => std::array::from_fn(|index| written.get(index).copied().unwrap_or(0.0)),
        };

        std::array::from_fn(|index| {
          let key: SoundChannelKey = KEYS[index];
          let value: f64 = if channel.has(key) {
            f64::from(channel.get_integer(key, engine))
          } else {
            f64::from(seconds[index])
          };

          to_millis(value * 1000.0)
        })
      }
      None => KEYS.map(|key| to_millis(f64::from(channel.get_integer(key, engine)))),
    }
  }

  /// Lists the particles every catalog effect plays.
  pub(crate) fn list_particles(catalog: &EnvironmentCatalog) -> Vec<String> {
    catalog
      .ambient_effects
      .iter()
      .map(|effect| effect.get_text(AmbientEffectKey::Particles, catalog.engine).to_owned())
      .filter(|particles| !particles.is_empty())
      .collect()
  }

  /// Reads one effect: its life floored to whole milliseconds, and a blast only when `wind_blast_strength` is written.
  fn read_effect(effect: &AmbientEffect, catalog: &EnvironmentCatalog) -> WorldAmbientEffect {
    let engine: XrayEngine = catalog.engine;
    let wind_blast: WorldWindBlast = if effect.has(AmbientEffectKey::WindBlastStrength) {
      WorldWindBlast {
        strength: effect.get_number(AmbientEffectKey::WindBlastStrength, engine),
        longitude: effect
          .get_number(AmbientEffectKey::WindBlastLongitude, engine)
          .to_radians(),
        in_time: Self::get_ramp_duration(effect.get_number(AmbientEffectKey::WindBlastInTime, engine)),
        out_time: Self::get_ramp_duration(effect.get_number(AmbientEffectKey::WindBlastOutTime, engine)),
      }
    } else {
      WorldWindBlast::default()
    };

    WorldAmbientEffect {
      particles: effect.get_text(AmbientEffectKey::Particles, engine).to_owned(),
      life_time: Self::floor_milliseconds(effect.get_number(AmbientEffectKey::LifeTime, engine)),
      offset: effect.get_vector::<3>(AmbientEffectKey::Offset, engine),
      wind_gust_factor: effect.get_number(AmbientEffectKey::WindGustFactor, engine),
      wind_blast,
      sound: None,
    }
  }

  /// Floors `seconds` to whole milliseconds, as `iFloor(seconds * 1000)` does.
  fn floor_milliseconds(seconds: f32) -> Duration {
    Duration::from_millis((seconds * 1000.0).floor().max(0.0) as u64)
  }

  /// Returns a wind blast ramp duration; zero for negative or invalid values.
  fn get_ramp_duration(seconds: f32) -> Duration {
    if seconds.is_nan() {
      Duration::ZERO
    } else {
      Duration::from_secs_f32(seconds.clamp(0.0, Self::LONGEST_BLAST_RAMP))
    }
  }
}
