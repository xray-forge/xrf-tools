use std::time::Duration;

use serde::Serialize;
use xrf_world::WorldAmbientReport;

use crate::weather::game_ambient_effect_reading::GameAmbientEffectReading;

/// Weather's ambient effects near a view's camera for agents, from [`WorldAmbientReport`].
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameAmbientReading<'a> {
  /// Playing effect, or null.
  pub(crate) effect: Option<GameAmbientEffectReading<'a>>,
  /// Whether the camera is indoors, where no effect starts.
  pub(crate) is_indoors: bool,
  /// Real milliseconds until the next effect may start.
  #[serde(with = "xrf_units::duration_ms")]
  pub(crate) wait_ms: Duration,
  /// Number of effects started since the level opened.
  pub(crate) played: u32,
}

impl<'a> GameAmbientReading<'a> {
  /// Creates the reading of `ambient`.
  pub(crate) fn of(ambient: &'a WorldAmbientReport) -> Self {
    Self {
      effect: ambient.effect.as_ref().map(GameAmbientEffectReading::of),
      is_indoors: ambient.is_indoors,
      wait_ms: ambient.wait,
      played: ambient.played,
    }
  }
}
