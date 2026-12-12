use crate::loot::ui_loot_item::UiLootItem;

/// The loot window, as X-Ray's actor menu searches a dead body or a box: the searched holder's `title`, what the player
/// `carried` with the `weight` it carries against what it may carry, and what the holder keeps (`searched`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UiLoot {
  pub title: String,
  pub weight: String,
  pub carried: Vec<UiLootItem>,
  pub searched: Vec<UiLootItem>,
}
