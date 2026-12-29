use xrf_game_inventory::InventoryCommand;
use xrf_game_objects::ObjectId;
use xrf_game_state::{GameControl, GameInventoryModel, GameItemModel, GameSearchModel};
use xrf_game_ui::{UiSearch, UiSearchAction, UiSearchItem};

use crate::screen::game_player_ask::GamePlayerAsk;

/// Conversion between a searched holder's model and `xrf-game-ui`'s search window.
pub(crate) struct GameSearchWindow;

impl GameSearchWindow {
  /// Creates the window that searches `searchable` beside the player's `inventory`.
  pub(crate) fn create(searchable: &GameSearchModel, inventory: &GameInventoryModel) -> UiSearch {
    UiSearch {
      title: searchable.name.clone(),
      weight: inventory.describe_weight(),
      carried: inventory
        .items
        .iter()
        .map(|item| Self::create_item(item, !item.is_kept))
        .collect(),
      // Items the player cannot give away can still be taken.
      searched: searchable
        .items
        .iter()
        .map(|item| Self::create_item(item, true))
        .collect(),
    }
  }

  /// Returns the request of the player searching `holder` for the window's `action`.
  pub(crate) fn read(action: UiSearchAction, holder: ObjectId) -> GamePlayerAsk {
    let holder: u64 = holder.get_raw();

    GamePlayerAsk::Control(GameControl::Inventory(match action {
      UiSearchAction::Take { item } => InventoryCommand::Take { item },
      UiSearchAction::Put { item } => InventoryCommand::Put { holder, item },
      UiSearchAction::TakeAll => InventoryCommand::TakeAll { holder },
      UiSearchAction::Close => return GamePlayerAsk::Close,
    }))
  }

  /// Creates the row of `item`, which can move to the other side when `is_movable`.
  fn create_item(item: &GameItemModel, is_movable: bool) -> UiSearchItem {
    UiSearchItem {
      id: item.id.get_raw(),
      name: item.entity.to_string(),
      weight: format!("{:.2} kg", item.weight_kg),
      uses: item.describe_uses(),
      is_movable,
    }
  }
}
