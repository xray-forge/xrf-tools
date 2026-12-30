use serde::Serialize;
use xrf_game_definition::DefinitionChoice;

/// Clock that the duration of an effect runs on.
#[derive(Clone, Copy, Debug, Default, DefinitionChoice, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectClock {
  /// Seconds of play, whatever the time factor.
  #[default]
  Simulation,
  /// Seconds of the world's day, which pass faster with the time factor and at once when time is advanced.
  Game,
}
