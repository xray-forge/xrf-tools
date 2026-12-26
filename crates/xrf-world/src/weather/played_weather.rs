use std::sync::Arc;

use xrf_engine_target::XrayEngine;
use xrf_environment::{WeatherDescriptor, WeatherPlayedKeyframe, WeatherSunSource};

use crate::contract::weather::world_weather_control::WorldWeatherControl;
use crate::host::world_level_weather::WorldLevelWeather;

/// Weather a viewport plays: keyframes sorted by time, over the weather data of its level.
pub(crate) struct PlayedWeather {
  pub keyframes: Vec<WeatherPlayedKeyframe>,
  pub level: Arc<WorldLevelWeather>,
  /// Whether it is a keyframe set by hand, whose sun uses its own angles on either engine.
  pub is_manual: bool,
}

impl PlayedWeather {
  /// Creates the weather of a cycle of the level's game.
  pub(crate) fn cycle(keyframes: Vec<WeatherDescriptor>, level: Arc<WorldLevelWeather>) -> Self {
    Self {
      keyframes: keyframes
        .into_iter()
        .map(|keyframe| WeatherPlayedKeyframe::of(Arc::new(keyframe)))
        .collect(),
      level,
      is_manual: false,
    }
  }

  /// Creates the weather of a keyframe set by hand, as a cycle of one.
  pub(crate) fn keyframe(keyframe: WeatherDescriptor, level: Arc<WorldLevelWeather>) -> Self {
    Self {
      keyframes: vec![WeatherPlayedKeyframe::of(Arc::new(keyframe))],
      level,
      is_manual: true,
    }
  }

  pub(crate) fn get_engine(&self) -> XrayEngine {
    self.level.engine
  }

  /// Returns the keyframes of a named effect.
  ///
  /// Over a keyframe set by hand, an effect without its own sun takes the keyframe's.
  pub(crate) fn get_effect(&self, name: &str) -> Option<Vec<WeatherPlayedKeyframe>> {
    let effect: &Vec<WeatherDescriptor> = self.level.effects.get(name)?;
    let sun: Option<[f32; 3]> = self
      .keyframes
      .first()
      .filter(|_| self.is_manual)
      .and_then(|keyframe| keyframe.descriptor.sun_direction);

    Some(
      effect
        .iter()
        .map(|keyframe| {
          let descriptor: WeatherDescriptor = match (keyframe.sun_direction, sun) {
            (None, Some(direction)) => WeatherDescriptor {
              sun_direction: Some(direction),
              ..keyframe.clone()
            },
            _ => keyframe.clone(),
          };

          WeatherPlayedKeyframe::of(Arc::new(descriptor))
        })
        .collect(),
    )
  }

  /// Returns the source of the sun's position.
  ///
  /// The extended engine uses its table when the game has one. Otherwise the sun is astronomical when `control` asks
  /// for it, else placed by the keyframes. A keyframe set by hand always uses its own angles.
  pub(crate) fn get_sun(&self, control: &WorldWeatherControl) -> WeatherSunSource<'_> {
    match &self.level.sun_table {
      _ if self.is_manual => WeatherSunSource::Authored,
      Some(positions) if self.level.engine == XrayEngine::Extended => WeatherSunSource::Table(positions),
      _ if control.is_dynamic_sun => WeatherSunSource::Dynamic,
      _ => WeatherSunSource::Authored,
    }
  }
}
