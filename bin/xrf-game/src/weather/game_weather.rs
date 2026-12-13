use xrf_world::{WorldWeatherPlay, WorldWeatherTransition};

use crate::weather::game_weather_names::GameWeatherNames;
use crate::weather::game_weather_view::GameWeatherView;

/// Weather played on the shown level, owned by presentation and never stepped, recorded or saved: the available names
/// and the cycle and effect last asked.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameWeather {
  names: GameWeatherNames,
  /// Cycle last asked to play; `None` before the first.
  cycle: Option<String>,
  /// Effect last asked to play; `None` when none was, it was stopped or the cycle changed.
  effect: Option<String>,
}

impl GameWeather {
  /// Creates the weather of a level with `names`.
  pub(crate) fn new(names: GameWeatherNames) -> Self {
    Self {
      names,
      cycle: None,
      effect: None,
    }
  }

  /// Plays the level's start cycle in `view` at once when the level is shown: its first offered, the first state cycle
  /// when a graph or Atmosfear resolves `weathers`, or the game's own where it offers none. When the game has no cycle,
  /// it plays none and logs it.
  pub(crate) fn start(&mut self, view: &dyn GameWeatherView) {
    let Some(start) = self.names.start.clone() else {
      log::warn!("The game has no weather cycle, so the level plays none");

      return;
    };

    log::info!("Weather plays the level's start cycle, '{start}'");
    self.play(view, &start, WorldWeatherTransition::Cut);
  }

  /// Plays cycle `name` in `view` with `transition`. The caller checks the name (`has_cycle`); the world reads the
  /// cycle on its workers and logs one that does not read, playing on.
  pub(crate) fn play(&mut self, view: &dyn GameWeatherView, name: &str, transition: WorldWeatherTransition) {
    view.play_weather(WorldWeatherPlay::Cycle { name: name.to_owned() }, transition);
    self.cycle = Some(name.to_owned());
    // A new cycle ends the effect playing, as the world's player does.
    self.effect = None;
  }

  /// Plays effect `name` in `view`, or stops the current one for `None`. The caller checks the name (`has_effect`).
  pub(crate) fn play_effect(&mut self, view: &dyn GameWeatherView, name: Option<&str>) {
    view.play_weather_effect(name);
    self.effect = name.map(str::to_owned);
  }

  /// Returns the cycle last asked to play.
  pub(crate) fn get_cycle(&self) -> Option<&str> {
    self.cycle.as_deref()
  }

  /// Returns the effect last asked to play.
  pub(crate) fn get_effect(&self) -> Option<&str> {
    self.effect.as_deref()
  }

  pub(crate) fn get_names(&self) -> &GameWeatherNames {
    &self.names
  }

  /// Returns whether the game has cycle `name`, offered by the level or not, as X-Ray `level.set_weather` accepts any.
  pub(crate) fn has_cycle(&self, name: &str) -> bool {
    self.names.cycles.iter().any(|cycle| cycle == name)
  }

  /// Returns whether the game has weather effect `name`.
  pub(crate) fn has_effect(&self, name: &str) -> bool {
    self.names.effects.iter().any(|effect| effect == name)
  }
}
