use xrf_environment::WeatherCycle;
use xrf_error::{XrfError, XrfResult};
use xrf_level_source::LevelEnvironment;

use crate::request::LEVEL_MAP_WEATHER_CYCLE;

/// Choice of the weather a level map is drawn in.
pub(crate) struct LevelMapWeather;

impl LevelMapWeather {
  /// Returns the name of the cycle `asked` for, or by default the engine's map weather, else the cycle the level starts
  /// in.
  ///
  /// Returns `None` when nothing is asked for and the game has no such cycle that can play.
  ///
  /// # Errors
  ///
  /// Returns an error when the game has no cycle of the name asked for, or it has no keyframe to play.
  pub(crate) fn choose(environment: &LevelEnvironment, asked: Option<&str>) -> XrfResult<Option<String>> {
    let Some(name) = asked else {
      return Ok(
        environment
          .catalog
          .find_cycle(LEVEL_MAP_WEATHER_CYCLE)
          .filter(|cycle| Self::can_play(cycle))
          .or_else(|| environment.get_start_cycle().filter(|cycle| Self::can_play(cycle)))
          .map(|cycle| cycle.name.clone()),
      );
    };
    let cycle: &WeatherCycle = environment
      .catalog
      .find_cycle(name)
      .ok_or_else(|| XrfError::not_found(format!("There is no weather cycle '{name}'")))?;

    if !Self::can_play(cycle) {
      return Err(XrfError::invalid(format!(
        "The weather cycle '{name}' has no keyframe with a time of day"
      )));
    }

    Ok(Some(cycle.name.clone()))
  }

  /// Returns whether `cycle` has a keyframe the engine loads.
  fn can_play(cycle: &WeatherCycle) -> bool {
    cycle.keyframes.iter().any(|keyframe| keyframe.time.is_some())
  }
}
