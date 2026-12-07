use std::time::Duration;

use serde::Serialize;
use xrf_world::WorldAmbientReport;

use crate::weather::game_ambient_effect_reading::GameAmbientEffectReading;

/// The weather's ambient effects near a view's camera as agents read them, the wait named with its unit, as
/// [`WorldAmbientReport`] keeps them.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameAmbientReading<'a> {
  /// The effect playing, or null.
  pub effect: Option<GameAmbientEffectReading<'a>>,
  /// Whether the camera stands indoors, where none starts.
  pub is_indoors: bool,
  /// Real milliseconds until the next may start, zero once it may.
  #[serde(with = "xrf_utils::duration_ms")]
  pub wait_ms: Duration,
  /// How many have started since the level opened.
  pub played: u32,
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
