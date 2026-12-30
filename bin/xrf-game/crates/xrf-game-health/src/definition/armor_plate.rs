use serde::Serialize;
use xrf_game_contract::BodyZoneKind;
use xrf_game_definition::{Definition, DefinitionReference};

/// Bones covered by armour of one strength.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct ArmorPlate {
  /// Body zones under the plate.
  pub zones: Vec<DefinitionReference<BodyZoneKind>>,
  /// Bones of the wearer's model under the plate, beside those of its zones.
  pub bones: Vec<String>,
  /// Piercing needed to pass the plate, before the item's condition weakens it.
  #[field(min = 0)]
  pub armor: f32,
}
