use serde::Serialize;
use xrf_game_definition::Definition;

/// The bones one thickness of armour covers.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct ArmorPlate {
  /// The bones of the wearer's model it covers.
  pub bones: Vec<String>,
  /// How much piercing it takes to pass it, before its item's condition weakens it.
  #[field(min = 0)]
  pub armor: f32,
}
