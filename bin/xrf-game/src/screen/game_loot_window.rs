use xrf_game_inventory::InventoryCommand;
use xrf_game_ui::{UiLoot, UiLootAction, UiLootItem};

use crate::state::game_inventory_frame::GameInventoryFrame;
use crate::state::game_item_frame::GameItemFrame;
use crate::state::game_loot_frame::GameLootFrame;

/// The loot window over the frame: `xrf-game-ui`'s model of a holder searched beside the player's inventory, and the
/// inventory commands each click asks for.
pub(crate) struct GameLootWindow;

impl GameLootWindow {
  /// The window searching `loot` beside the player's `inventory`: the holder's name, the player's weight, and both
  /// sides' items.
  pub(crate) fn create(loot: &GameLootFrame, inventory: &GameInventoryFrame) -> UiLoot {
    UiLoot {
      title: loot.name.clone(),
      weight: inventory.describe_weight(),
      carried: inventory.items.iter().map(Self::create_item).collect(),
      searched: loot.items.iter().map(Self::create_item).collect(),
    }
  }

  /// The commands `action` asks of `owner` searching `loot` as the window showed it: take all takes each searched item
  /// in the order shown, each refused on its own; none for closing, which is the window's.
  pub(crate) fn read(action: UiLootAction, loot: &GameLootFrame, owner: u64) -> Vec<InventoryCommand> {
    let holder: u64 = loot.holder.get_raw();
    let take = |item: u64| InventoryCommand::TakeFrom { owner, holder, item };

    match action {
      UiLootAction::Take { item } => vec![take(item)],
      UiLootAction::Put { item } => vec![InventoryCommand::PutInto { owner, holder, item }],
      UiLootAction::TakeAll => loot.items.iter().map(|item| take(item.id.get_raw())).collect(),
      UiLootAction::Close => Vec::new(),
    }
  }

  fn create_item(item: &GameItemFrame) -> UiLootItem {
    UiLootItem {
      id: item.id.get_raw(),
      name: item.section.clone(),
      weight: format!("{:.2} kg", item.weight_kg),
      uses: item.describe_uses(),
    }
  }
}
