use serde::Serialize;
use xrf_game_definition::DefinitionChoice;

/// Rule by which armour answers a damage type.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ArmorRule {
  /// The plate over the bone hit leaves a share of the power, by the hit's piercing. A bone without one leaves all.
  Plates,
  /// The armour takes its protection from the power, wherever the hit lands.
  Flat,
  /// The armour lets all of it through.
  None,
}
