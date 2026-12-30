use serde::Serialize;
use xrf_game_definition::Definition;

/// Room inside an item for others that lie there in no slot, as in a bag.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct ItemContainer {
  /// Weight that fits in it, with what those items carry themselves. What is in the item's own slots does not count.
  #[field(above = 0, unit = "kilograms")]
  pub max_weight: f32,
}
