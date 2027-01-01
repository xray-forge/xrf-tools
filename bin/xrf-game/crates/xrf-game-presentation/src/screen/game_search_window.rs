use xrf_game_inventory::InventoryCommand;
use xrf_game_objects::ObjectId;
use xrf_game_state::{GameControl, GameInventoryModel, GameItemModel, GameSearchModel};
use xrf_game_ui::{UiSearch, UiSearchAction, UiSearchItem};

use crate::screen::game_player_request::GamePlayerRequest;

/// Conversion between a searched holder's model and `xrf-game-ui`'s search window.
pub(crate) struct GameSearchWindow;

impl GameSearchWindow {
  /// Creates the window that searches `searchable` beside the player's `inventory`. What is ready to the player in a
  /// slot of a searched bag is on the bag's side alone.
  pub(crate) fn create(searchable: &GameSearchModel, inventory: &GameInventoryModel) -> UiSearch {
    UiSearch {
      title: searchable.name.clone(),
      weight: inventory.describe_weight(),
      carried: inventory
        .items
        .iter()
        .filter(|item| !searchable.items.iter().any(|searched| searched.id == item.id))
        .map(|item| {
          let is_movable: bool = (searchable.is_own || !item.is_kept) && !searchable.path.contains(&item.id);

          Self::create_item(item, is_movable, searchable)
        })
        .collect(),
      // Items the player cannot give away can still be taken.
      searched: searchable
        .items
        .iter()
        .map(|item| Self::create_item(item, true, searchable))
        .collect(),
    }
  }

  /// Returns the request of the player searching `holder` for the window's `action`.
  pub(crate) fn read(action: UiSearchAction, holder: ObjectId) -> GamePlayerRequest {
    let holder: u64 = holder.get_raw();

    GamePlayerRequest::Control(GameControl::Inventory(match action {
      UiSearchAction::Take { item } => InventoryCommand::Take { item },
      UiSearchAction::Put { item } => InventoryCommand::Put { holder, item },
      UiSearchAction::Open { item } => return GamePlayerRequest::Open(item),
      UiSearchAction::TakeAll => InventoryCommand::TakeAll { holder },
      UiSearchAction::Close => return GamePlayerRequest::Close,
    }))
  }

  /// Creates the row of `item` beside `searchable`, which can move to the other side when `is_movable`. The bag that is
  /// open is not offered to be opened.
  fn create_item(item: &GameItemModel, is_movable: bool, searchable: &GameSearchModel) -> UiSearchItem {
    UiSearchItem {
      id: item.id.get_raw(),
      name: item.entity.to_string(),
      weight: format!("{:.2} kg", item.weight_kg),
      uses: item.describe_uses(),
      contents: item
        .contents
        .filter(|_| searchable.path.first().is_none_or(|holder| *holder != item.id)),
      is_movable,
    }
  }
}
