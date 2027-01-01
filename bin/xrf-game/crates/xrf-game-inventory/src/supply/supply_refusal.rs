use xrf_game_objects::EntityName;

use crate::inventory::inventory_error::InventoryError;

/// Entity of a supply that was not made.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SupplyRefusal {
  pub entity: EntityName,
  pub error: InventoryError,
}
