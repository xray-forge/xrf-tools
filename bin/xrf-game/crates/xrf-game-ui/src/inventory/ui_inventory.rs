use crate::inventory::ui_inventory_item::UiInventoryItem;
use crate::inventory::ui_inventory_quick::UiInventoryQuick;

/// The player's inventory window, as X-Ray's actor menu shows the actor's own side: the `weight` carried against what
/// it may carry, the four `quick` slots, and the `items` held in place order, each with what may be done with it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UiInventory {
  pub weight: String,
  pub quick: Vec<UiInventoryQuick>,
  pub items: Vec<UiInventoryItem>,
}
