use serde::Serialize;
use xrf_game_definition::Definition;

/// Bones covered by armour of one strength.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct ArmorPlate {
  /// Bones of the wearer's model under the plate.
  pub bones: Vec<String>,
  /// Piercing needed to pass the plate, before the item's condition weakens it.
  #[field(min = 0)]
  pub armor: f32,
}
