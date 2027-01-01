use std::sync::Arc;

use serde_json::json;
use xrf_game_definition::DefinitionChoice;
use xrf_game_devtools::{DevtoolsItem, DevtoolsItems, DevtoolsItemsPanel, DevtoolsItemsRequest, DevtoolsPanel};
use xrf_game_presentation::{GameCatalogItem, GameItemCatalog};
use xrf_game_server::{GameActionCommands, GameServerLine};
use xrf_item::{ITEM_CATEGORIES, Item};

use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panel_request::GamePanelRequest;
use crate::devtools::game_panel_source::GamePanelSource;

/// Game side of the items panel: the tree's item catalog, relisted when it changes, with pictures for the drawn rows.
///
/// A Give becomes the console's `action give_item` lines, so it is recorded like any other.
#[derive(Default)]
pub(crate) struct GameItemsPanel {
  view: DevtoolsItemsPanel,
  /// Listed catalog; `None` while no tree is mounted.
  listed: Option<Arc<GameItemCatalog>>,
  /// Whether a fill has listed the catalog or its absence.
  is_listed: bool,
  /// Raw id of the running game's player, whom items are given to; `None` before its first frame.
  player: Option<u64>,
  /// Rows given pictures at the last fill.
  pictured: Vec<usize>,
}

impl GameItemsPanel {
  /// Name of the action that gives an item.
  const GIVE_ITEM: &'static str = "give_item";

  /// Message shown before a load mounted a tree.
  const NO_TREE: &'static str = "No tree mounted yet: the items list once a game starts";

  /// Message for a tree without items.
  const NO_ITEMS: &'static str = "The tree lists no item with a picture";

  pub(crate) fn get_view_mut(&mut self) -> &mut DevtoolsItemsPanel {
    &mut self.view
  }

  /// Lists `catalog`'s items in `items`, or shows why there are none.
  fn list(items: &mut DevtoolsItems, catalog: Option<&GameItemCatalog>) {
    items.categories = ITEM_CATEGORIES.iter().map(|entry| String::from(entry.label)).collect();
    items.items = catalog.map_or_else(Vec::new, |catalog| {
      catalog.get_items().iter().map(Self::create_item).collect()
    });
    items.absent = match catalog {
      None => Some(String::from(Self::NO_TREE)),
      Some(catalog) if catalog.get_items().is_empty() => Some(String::from(Self::NO_ITEMS)),
      Some(_) => None,
    };
  }

  fn create_item(listed: &GameCatalogItem) -> DevtoolsItem {
    let item: &Item = &listed.item;

    DevtoolsItem {
      entity: listed.entity.to_string(),
      category: ITEM_CATEGORIES
        .iter()
        .position(|entry| entry.category == item.category)
        .unwrap_or_default(),
      name: listed.name.clone(),
      brief: listed.describe_brief(),
      details: std::iter::once(format!("type {}", listed.r#type.get_name()))
        .chain(listed.description.iter().cloned())
        .collect(),
      cells: [item.icon.cells.columns, item.icon.cells.rows],
      picture: None,
    }
  }

  /// Sets decoded pictures on the rows the last build drew and clears them from the others.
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

      item.picture = icons.find_uri(listed).map(String::from);
      self.pictured.push(row);
    }
  }
}

impl GamePanelSource for GameItemsPanel {
  fn lend_view(&mut self) -> &mut dyn DevtoolsPanel {
    self.get_view_mut()
  }

  /// Relists the catalog when it changed, sets why giving is refused without a game, and updates the pictures.
  fn fill(&mut self, context: &GamePanelContext<'_>) {
    if !self.is_listed || self.listed.as_ref().map(Arc::as_ptr) != context.items.map(Arc::as_ptr) {
      self.is_listed = true;
      self.listed = context.items.cloned();
      self.pictured.clear();
      Self::list(self.view.get_items_mut(), self.listed.as_deref());
    }

    self.player = context
      .game_loop
      .and_then(|game_loop| game_loop.get_snapshots().get_latest())
      .map(|frame| frame.state.player.get_raw());
    self.view.get_items_mut().give_refusal = context
      .game_loop
      .is_none()
      .then(|| String::from(GameServerLine::NO_GAME));
    self.show_pictures(context);
  }

  /// Takes each Give as one `action give_item` line per item, for the player.
  ///
  /// An entity that no line accepts gives nothing and is logged as an error.
  fn take_requests(&mut self) -> Vec<GamePanelRequest> {
    let items: &mut DevtoolsItems = self.view.get_items_mut();

    let mut requests: Vec<GamePanelRequest> = Vec::new();

    for request in items.take_asked() {
      match request {
        DevtoolsItemsRequest::Give { item, count } => {
          let Some(item) = items.items.get(item) else {
            continue;
          };

          match GameActionCommands::create_line(Self::GIVE_ITEM, &json!({ "object": self.player, "item": item.entity }))
          {
            Ok(line) => requests.extend((0..count).map(|_| GamePanelRequest::Console(line.clone()))),
            Err(error) => log::error!("The items panel cannot give [{}]: {error}", item.entity),
          }
        }
      }
    }

    requests
  }
}
