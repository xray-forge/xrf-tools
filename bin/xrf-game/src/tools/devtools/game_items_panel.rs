use std::sync::Arc;

use xrf_game_command::CommandDeclaration;
use xrf_game_devtools::{DevtoolsItem, DevtoolsItems, DevtoolsItemsPanel, DevtoolsItemsRequest, DevtoolsPanel};

use crate::catalog::game_catalog_item::GameCatalogItem;
use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::catalog::game_item_category::GameItemCategory;
use crate::console::commands::inventory::game_inventory_give_command::{
  GameInventoryGiveArguments, GameInventoryGiveCommand,
};
use crate::console::game_console_state::GameConsoleState;
use crate::tools::devtools::game_panel_ask::GamePanelAsk;
use crate::tools::devtools::game_panel_context::GamePanelContext;
use crate::tools::devtools::game_panel_source::GamePanelSource;

/// Game side of the items panel: lists the host's item catalog, rebuilt only when the host's catalog changes, gives
/// the pictures of the rows the last build drew from the overlay's item icons, and turns a Give into the console's
/// `inventory give` lines, so a give is recorded as any other.
#[derive(Default)]
pub(crate) struct GameItemsPanel {
  view: DevtoolsItemsPanel,
  /// The catalog listed; `None` while no tree is mounted.
  listed: Option<Arc<GameItemCatalog>>,
  /// Whether a fill listed anything yet, its absence included.
  is_listed: bool,
  /// Rows given a picture at the last fill.
  pictured: Vec<usize>,
}

impl GameItemsPanel {
  /// Message before a load mounted a tree.
  const NO_TREE: &'static str = "No tree mounted yet: the items list once a game starts";

  /// Message for a tree listing no item.
  const NO_ITEMS: &'static str = "The tree lists no item section with a picture";

  pub(crate) fn get_view_mut(&mut self) -> &mut DevtoolsItemsPanel {
    &mut self.view
  }

  /// Lists `catalog`'s items in `items`, or why there are none.
  fn list(items: &mut DevtoolsItems, catalog: Option<&GameItemCatalog>) {
    items.categories = GameItemCategory::ALL
      .iter()
      .map(|category| String::from(category.get_title()))
      .collect();
    items.items = catalog.map_or_else(Vec::new, |catalog| {
      catalog.get_items().iter().map(Self::create_item).collect()
    });
    items.absent = match catalog {
      None => Some(String::from(Self::NO_TREE)),
      Some(catalog) if catalog.get_items().is_empty() => Some(String::from(Self::NO_ITEMS)),
      Some(_) => None,
    };
  }

  fn create_item(item: &GameCatalogItem) -> DevtoolsItem {
    DevtoolsItem {
      section: item.section.clone(),
      category: GameItemCategory::ALL
        .iter()
        .position(|category| *category == item.category)
        .unwrap_or_default(),
      name: item.name.clone(),
      brief: item.describe_brief(),
      details: std::iter::once(format!("class {}", item.class))
        .chain(item.description.iter().cloned())
        .collect(),
      cells: [item.picture.width, item.picture.height],
      picture: None,
    }
  }

  /// Gives the rows the last build drew their pictures, as far as decoded, and takes them from rows no longer drawn.
  fn show_pictures(&mut self, context: &GamePanelContext<'_>) {
    let items: &mut DevtoolsItems = self.view.get_items_mut();
    let drawn: Vec<usize> = items.take_drawn();

    for row in self.pictured.drain(..) {
      if let Some(item) = items.items.get_mut(row) {
        item.picture = None;
      }
    }

    let (Some(catalog), Some(icons)) = (self.listed.as_deref(), context.item_icons) else {
      return;
    };

    for row in drawn {
      let (Some(item), Some(listed)) = (items.items.get_mut(row), catalog.get_items().get(row)) else {
        continue;
      };

      item.picture = icons.find_uri(&listed.picture).map(String::from);
      self.pictured.push(row);
    }
  }
}

impl GamePanelSource for GameItemsPanel {
  fn lend_view(&mut self) -> &mut dyn DevtoolsPanel {
    self.get_view_mut()
  }

  /// Fills the panel: lists the host's catalog when it changed, says why giving is refused without a game, and gives
  /// the drawn rows their pictures.
  fn fill(&mut self, context: &GamePanelContext<'_>) {
    if !self.is_listed || self.listed.as_ref().map(Arc::as_ptr) != context.items.map(Arc::as_ptr) {
      self.is_listed = true;
      self.listed = context.items.cloned();
      self.pictured.clear();
      Self::list(self.view.get_items_mut(), self.listed.as_deref());
    }

    self.view.get_items_mut().give_refusal = context
      .game_loop
      .is_none()
      .then(|| String::from(GameConsoleState::NO_GAME));
    self.show_pictures(context);
  }

  /// Takes each Give as one `inventory give` line an item, for the player. A section no line takes, which only a
  /// catalog section past the word's bounds makes, gives nothing and is logged as the error it is.
  fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    let items: &mut DevtoolsItems = self.view.get_items_mut();

    let mut asks: Vec<GamePanelAsk> = Vec::new();

    for ask in items.take_asked() {
      match ask {
        DevtoolsItemsRequest::Give { item, count } => {
          let Some(item) = items.items.get(item) else {
            continue;
          };

          match GameInventoryGiveCommand::create_line(&GameInventoryGiveArguments {
            section: item.section.clone(),
            owner: None,
          }) {
            Ok(line) => asks.extend((0..count).map(|_| GamePanelAsk::Console(line.clone()))),
            Err(refusal) => log::error!("The items panel cannot give [{}]: {refusal}", item.section),
          }
        }
      }
    }

    asks
  }
}
