use crate::inventory::ui_inventory_item::UiInventoryItem;
use crate::inventory::ui_inventory_quick::UiInventoryQuick;

/// Player's inventory window, like the actor's side of X-Ray's actor menu.
///
/// It shows the carried `weight` against the limit, the four `quick` slots, and the `items` in place order with their
/// actions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UiInventory {
  pub weight: String,
  pub quick: Vec<UiInventoryQuick>,
  pub items: Vec<UiInventoryItem>,
}
