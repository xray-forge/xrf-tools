use xrf_engine_target::XrayEngine;
use xrf_math::{EPS, Vector3d};

use crate::mixer::weather_dynamic_sun::WeatherDynamicSun;
use crate::mixer::weather_mix::WeatherMix;
use crate::mixer::weather_mix_keyframe::WeatherMixKeyframe;
use crate::mixer::weather_mix_point::WeatherMixPoint;
use crate::mixer::weather_modifier::WeatherModifier;
use crate::mixer::weather_modifiers_sum::WeatherModifiersSum;
use crate::mixer::weather_sun_source::WeatherSunSource;
use crate::weather::{WeatherDescriptor, WeatherTime};

/// Mixes keyframes at a time of day as `CEnvironment::lerp` does, with the modifiers that reach the view.
#[derive(Clone, Copy, Debug)]
pub struct WeatherMixer<'a> {
  pub engine: XrayEngine,
  pub sun: WeatherSunSource<'a>,
  /// The level's `level.env_mod` volumes.
  pub modifiers: &'a [WeatherModifier],
}

impl WeatherMixer<'_> {
  /// Mixes a cycle's keyframes, sorted by time, at a point; `None` for a cycle without keyframes.
  pub fn mix(&self, keyframes: &[WeatherDescriptor], point: WeatherMixPoint) -> Option<WeatherMix> {
    let time: f32 = WeatherTime::of_day(point.time);
    let [from, to] = Self::select(keyframes, time)?;

    Some(self.mix_pair(
      [
        WeatherMixKeyframe::of(&keyframes[from]),
        WeatherMixKeyframe::of(&keyframes[to]),
      ],
      point,
    ))
  }

  /// Mixes two keyframes at a time of day between them. The engine keeps such a pair from frame to frame instead of
  /// selecting one around the time on each frame.
  pub fn mix_pair(&self, [a, b]: [WeatherMixKeyframe<'_>; 2], point: WeatherMixPoint) -> WeatherMix {
    let WeatherMixPoint { time, view } = point;
    let time: f32 = WeatherTime::of_day(time);
    let modified: WeatherModifiersSum = WeatherModifiersSum::at(self.modifiers, view);
    let scale: f32 = modified.get_scale();
    let between: [f32; 2] = [a.time, b.time];
    let (a, b) = (a.descriptor, b.descriptor);
    let f: f32 = Self::weigh(time, between);
    let scalar = |a: f32, b: f32| (1.0 - f) * a + f * b;
    // A value that some modifier reaches is `(mix + added) / (power + 1)`.
    let modify = |flag: u16, value: f32, added: f32| {
      if modified.has(flag) {
        (value + added) * scale
      } else {
        value
      }
    };
    let modify_vector = |flag: u16, value: [f32; 3], added: [f32; 3]| -> [f32; 3] {
      std::array::from_fn(|axis| modify(flag, value[axis], added[axis]))
    };
    let far_plane: f32 = modify(
      WeatherModifier::FAR_PLANE,
      scalar(a.far_plane, b.far_plane),
      modified.far_plane,
    );
    let fog_density: f32 = modify(
      WeatherModifier::FOG_DENSITY,
      scalar(a.fog_density, b.fog_density),
      modified.fog_density,
    );
    let hemi_color: [f32; 4] = {
      let [red, green, blue, alpha] = Self::lerp(f, &a.hemi_color, &b.hemi_color);
      let [red, green, blue] = modify_vector(WeatherModifier::HEMI_COLOR, [red, green, blue], modified.hemi_color);

      [red, green, blue, alpha]
    };
    let fog_distance: f32 = match self.engine {
      XrayEngine::Vanilla => scalar(a.fog_distance, b.fog_distance),
      // `clamp(fog_distance, 1.f, far_plane - 10)`, the low bound first.
      XrayEngine::Extended => {
        let distance: f32 = scalar(a.fog_distance, b.fog_distance);

        if distance < 1.0 {
          1.0
        } else {
          distance.min(far_plane - 10.0)
        }
      }
    };
    let MixedSun {
      color: sun_color,
      direction: sun_direction,
    } = self.mix_sun([a, b], time, f);

    WeatherMix {
      ambient_color: modify_vector(
        WeatherModifier::AMBIENT_COLOR,
        Self::lerp(f, &a.ambient_color, &b.ambient_color),
        modified.ambient,
      ),
      clouds_color: Self::lerp(f, &a.clouds_color, &b.clouds_color),
      clouds_rotation: scalar(a.clouds_rotation, b.clouds_rotation),
      far_plane,
      fog_color: modify_vector(
        WeatherModifier::FOG_COLOR,
        Self::lerp(f, &a.fog_color, &b.fog_color),
        modified.fog_color,
      ),
      fog_density,
      fog_distance,
      fog_far: 0.99 * fog_distance,
      fog_near: (1.0 - fog_density) * 0.85 * fog_distance,
      hemi_color,
      between,
      sky_color: modify_vector(
        WeatherModifier::SKY_COLOR,
        Self::lerp(f, &a.sky_color, &b.sky_color),
        modified.sky_color,
      ),
      sky_rotation: scalar(a.sky_rotation, b.sky_rotation),
      sun_color,
      sun_direction,
      time,
      tree_amplitude: scalar(a.tree_amplitude, b.tree_amplitude),
      tree_rotation: scalar(a.tree_rotation, b.tree_rotation),
      tree_speed: scalar(a.tree_speed, b.tree_speed),
      tree_wave: Self::lerp(f, &a.tree_wave, &b.tree_wave),
      water_intensity: scalar(a.water_intensity, b.water_intensity),
      sun_shafts_intensity: scalar(a.sun_shafts_intensity, b.sun_shafts_intensity),
      thunderbolt_collection: if f < 0.5 {
        &a.thunderbolt_collection
      } else {
        &b.thunderbolt_collection
      }
      .clone(),
      thunderbolt_duration: scalar(a.thunderbolt_duration, b.thunderbolt_duration),
      thunderbolt_period: scalar(a.thunderbolt_period, b.thunderbolt_period),
      rain_color: Self::lerp(f, &a.rain_color, &b.rain_color),
      rain_density: scalar(a.rain_density, b.rain_density),
      wind_direction: scalar(a.wind_direction, b.wind_direction),
      wind_speed: scalar(a.wind_speed, b.wind_speed),
      weight: f,
      modifiers: modified.count,
    }
  }

  /// Returns the mixed sun: from the keyframes' own directions, the astronomical sun, or the extended engine's sun
  /// table.
  fn mix_sun(&self, [a, b]: [&WeatherDescriptor; 2], time: f32, f: f32) -> MixedSun {
    let scalar = |a: f32, b: f32| (1.0 - f) * a + f * b;
    let color: [f32; 3] = std::array::from_fn(|axis| scalar(a.sun_color[axis], b.sun_color[axis]));

    match self.sun {
      WeatherSunSource::Authored => {
        let down: [f32; 3] = [0.0, -1.0, 0.0];
        let [from, to] = [a.sun_direction.unwrap_or(down), b.sun_direction.unwrap_or(down)];

        MixedSun {
          color,
          direction: Self::normalise(std::array::from_fn(|axis| scalar(from[axis], to[axis]))),
        }
      }
      // The engine passes the mixed `exec_time`, which runs backwards across midnight; at every other time it equals
      // this time of day.
      WeatherSunSource::Dynamic => {
        let sun: WeatherDynamicSun = WeatherSunSource::dynamic(time, scalar(a.sun_azimuth, b.sun_azimuth));

        MixedSun {
          color: color.map(|channel| channel * sun.blend),
          direction: sun.direction,
        }
      }
      WeatherSunSource::Table(positions) => MixedSun {
        color,
        direction: WeatherSunSource::table(positions, time),
      },
    }
  }

  /// Selects the first keyframe at or after the time and the one before it, as `SelectEnvs` does on a forced start.
  /// Around midnight these are the first and the last of the day.
  pub fn select(keyframes: &[WeatherDescriptor], time: f32) -> Option<[usize; 2]> {
    Self::select_by(keyframes, |keyframe| keyframe.time as f32, time)
  }

  /// Selects as [`Self::select`] does from any items sorted by their time of day.
  pub fn select_by<T>(keyframes: &[T], time_of: impl Fn(&T) -> f32, time: f32) -> Option<[usize; 2]> {
    let last: usize = keyframes.len().checked_sub(1)?;
    let next: usize = keyframes.partition_point(|keyframe| time_of(keyframe) < time);

    Some(match next {
      _ if next > last => [last, 0],
      0 => [last, 0],
      _ => [next - 1, next],
    })
  }

  /// Returns how far a time is from the first keyframe's time to the second's, 0 to 1, as `TimeWeight` does.
  ///
  /// The span crosses midnight where the first time is later. A time outside it gives 0.
  pub fn weigh(time: f32, [from, to]: [f32; 2]) -> f32 {
    let span: f32 = Self::get_elapsed(from, to);

    if span.abs() < EPS {
      return 0.0;
    }

    let is_within: bool = if from > to {
      time >= from || time <= to
    } else {
      time >= from && time <= to
    };

    if is_within {
      (Self::get_elapsed(from, time) / span).clamp(0.0, 1.0)
    } else {
      0.0
    }
  }

  /// Returns the seconds from one time of day to the next, across midnight where the second is earlier, as `TimeDiff`
  /// does.
  pub fn get_elapsed(from: f32, to: f32) -> f32 {
    if from > to {
      WeatherTime::DAY as f32 - from + to
    } else {
      to - from
    }
  }

  /// Mixes each component of two values, `f` of the way from the first to the second.
  fn lerp<const N: usize>(f: f32, a: &[f32; N], b: &[f32; N]) -> [f32; N] {
    std::array::from_fn(|index| (1.0 - f) * a[index] + f * b[index])
  }

  /// Returns a direction at unit length, or straight down for a zero one.
  fn normalise(direction: [f32; 3]) -> [f32; 3] {
    let direction: Vector3d = Vector3d::from(direction);
    let length: f32 = direction.length();

    if length > 0.0 {
      (&direction / length).to_array()
    } else {
      [0.0, -1.0, 0.0]
    }
  }
}

/// The sun of a mix: its colour, and the direction its light travels.
struct MixedSun {
  color: [f32; 3],
  direction: [f32; 3],
}
