use xrf_game_inventory::InventoryCommand;
use xrf_game_ui::{UiSearch, UiSearchAction, UiSearchItem};

use crate::state::game_inventory_frame::GameInventoryFrame;
use crate::state::game_item_frame::GameItemFrame;
use crate::state::game_search_frame::GameSearchFrame;

/// The search window over the frame: `xrf-game-ui`'s model of a holder searched beside the player's inventory, and the
/// inventory commands each click asks for.
pub(crate) struct GameSearchWindow;

impl GameSearchWindow {
  /// The window searching `searchable` beside the player's `inventory`: the holder's name, the player's weight, and both
  /// sides' items.
  pub(crate) fn create(searchable: &GameSearchFrame, inventory: &GameInventoryFrame) -> UiSearch {
    UiSearch {
      title: searchable.name.clone(),
      weight: inventory.describe_weight(),
      carried: inventory.items.iter().map(Self::create_item).collect(),
      searched: searchable.items.iter().map(Self::create_item).collect(),
    }
  }

  /// The commands `action` asks of `owner` searching `searchable` as the window showed it: take all takes each searched item
  /// in the order shown, each refused on its own; none for closing, which is the window's.
  pub(crate) fn read(action: UiSearchAction, searchable: &GameSearchFrame, owner: u64) -> Vec<InventoryCommand> {
    let holder: u64 = searchable.holder.get_raw();
    let take = |item: u64| InventoryCommand::Take { owner, item };

    match action {
      UiSearchAction::Take { item } => vec![take(item)],
      UiSearchAction::Put { item } => vec![InventoryCommand::Put { owner, holder, item }],
      UiSearchAction::TakeAll => searchable.items.iter().map(|item| take(item.id.get_raw())).collect(),
      UiSearchAction::Close => Vec::new(),
    }
  }

  fn create_item(item: &GameItemFrame) -> UiSearchItem {
    UiSearchItem {
      id: item.id.get_raw(),
      name: item.section.clone(),
      weight: format!("{:.2} kg", item.weight_kg),
      uses: item.describe_uses(),
    }
  }
}
