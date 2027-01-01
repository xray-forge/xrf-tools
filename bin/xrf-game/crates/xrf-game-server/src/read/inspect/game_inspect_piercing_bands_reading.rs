use serde::Serialize;
use xrf_game_health::ArmorPiercingBands;

/// Bands of piercing by which an inspected armour weighs bullets, as agents read them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectPiercingBandsReading {
  pub(crate) margin: f32,
  pub(crate) stopped_factor: f32,
}

impl GameInspectPiercingBandsReading {
  pub(crate) fn of(bands: &ArmorPiercingBands) -> Self {
    Self {
      margin: bands.margin,
      stopped_factor: bands.stopped_factor,
    }
  }
}
