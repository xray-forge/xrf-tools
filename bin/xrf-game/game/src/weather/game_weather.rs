use xrf_world::{WorldWeatherPlay, WorldWeatherTransition};

use crate::weather::game_weather_names::GameWeatherNames;
use crate::weather::game_weather_view::GameWeatherView;

/// The weather the game plays on the level it shows, presentation's alone, neither stepped nor recorded nor saved: the
/// names it plays by (`GameWeatherNames`), and the cycle and effect last asked of the view.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameWeather {
  names: GameWeatherNames,
  /// The cycle last asked to play, none before the first.
  cycle: Option<String>,
  /// The effect last asked to play, none where none was, it was stopped or the cycle changed.
  effect: Option<String>,
}

impl GameWeather {
  /// The weather of a level offering and holding `names`.
  pub(crate) fn new(names: GameWeatherNames) -> Self {
    Self {
      names,
      cycle: None,
      effect: None,
    }
  }

  /// Plays the level's first offered cycle in `view` at once, as the level is shown: where a graph or Atmosfear
  /// resolves the level's `weathers`, its first state's cycle. Where the level offers none the game has, it plays none
  /// and says so.
  pub(crate) fn start(&mut self, view: &dyn GameWeatherView) {
    let Some(first) = self.names.offered.first().cloned() else {
      log::warn!("The level offers no weather cycle the game has, so it plays none");

      return;
    };

    log::info!("Weather plays the level's first offered cycle, '{first}'");
    self.play(view, &first, WorldWeatherTransition::Cut);
  }

  /// Plays the cycle `name` in `view`, taking over as `transition` says. The name is the caller's to check
  /// (`has_cycle`); the world reads it on its workers and logs a cycle that does not read, playing on what it played.
  pub(crate) fn play(&mut self, view: &dyn GameWeatherView, name: &str, transition: WorldWeatherTransition) {
    view.play_weather(WorldWeatherPlay::Cycle { name: name.to_owned() }, transition);
    self.cycle = Some(name.to_owned());
    // A new cycle ends the effect playing, as the world's player does.
    self.effect = None;
  }

  /// Plays the effect `name` in `view`, or stops the one playing for none. The name is the caller's to check
  /// (`has_effect`).
  pub(crate) fn play_effect(&mut self, view: &dyn GameWeatherView, name: Option<&str>) {
    view.play_weather_effect(name);
    self.effect = name.map(str::to_owned);
  }

  /// The cycle last asked to play.
  pub(crate) fn get_cycle(&self) -> Option<&str> {
    self.cycle.as_deref()
  }

  /// The effect last asked to play.
  pub(crate) fn get_effect(&self) -> Option<&str> {
    self.effect.as_deref()
  }

  pub(crate) fn get_names(&self) -> &GameWeatherNames {
    &self.names
  }

  /// Whether the game has a cycle `name`, offered by the level or not, as X-Ray's `level.set_weather` takes any.
  pub(crate) fn has_cycle(&self, name: &str) -> bool {
    self.names.cycles.iter().any(|cycle| cycle == name)
  }

  /// Whether the game has a weather effect `name`.
  pub(crate) fn has_effect(&self, name: &str) -> bool {
    self.names.effects.iter().any(|effect| effect == name)
  }
}
