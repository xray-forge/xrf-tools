use xrf_game_inventory::InventoryCommand;
use xrf_game_objects::ObjectId;
use xrf_game_state::{GameControl, GameInventoryModel, GameItemModel, GameSearchModel};
use xrf_game_ui::{UiSearch, UiSearchAction, UiSearchItem};

use crate::screen::game_player_ask::GamePlayerAsk;

/// The search window over the holder's model: `xrf-game-ui`'s model of a holder searched beside the player's
/// inventory, and what each click asks of the game.
pub(crate) struct GameSearchWindow;

impl GameSearchWindow {
  /// The window searching `searchable` beside the player's `inventory`: the holder's name, the player's weight, and both
  /// sides' items.
  pub(crate) fn create(searchable: &GameSearchModel, inventory: &GameInventoryModel) -> UiSearch {
    UiSearch {
      title: searchable.name.clone(),
      weight: inventory.describe_weight(),
      carried: inventory.items.iter().map(Self::create_item).collect(),
      searched: searchable.items.iter().map(Self::create_item).collect(),
    }
  }

  /// What `action` asks of the player searching `holder`.
  pub(crate) fn read(action: UiSearchAction, holder: ObjectId) -> GamePlayerAsk {
    let holder: u64 = holder.get_raw();

    GamePlayerAsk::Control(GameControl::Inventory(match action {
      UiSearchAction::Take { item } => InventoryCommand::Take { item },
      UiSearchAction::Put { item } => InventoryCommand::Put { holder, item },
      UiSearchAction::TakeAll => InventoryCommand::TakeAll { holder },
      UiSearchAction::Close => return GamePlayerAsk::Close,
    }))
  }

  fn create_item(item: &GameItemModel) -> UiSearchItem {
    UiSearchItem {
      id: item.id.get_raw(),
      name: item.section.clone(),
      weight: format!("{:.2} kg", item.weight_kg),
      uses: item.describe_uses(),
    }
  }
}
