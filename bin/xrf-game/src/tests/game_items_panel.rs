//! The items panel's game side: what it lists from the host's catalog, and the lines a Give runs.

use std::sync::{Arc, Mutex};

use xrf_game_devtools::{DevtoolsItems, DevtoolsItemsRequest};
use xrf_game_settings::{GameSettings, GameSettingsStore};

use crate::catalog::game_catalog_item::GameCatalogItem;
use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::catalog::game_item_category::GameItemCategory;
use crate::catalog::game_item_picture::GameItemPicture;
use crate::console::game_console_state::GameConsoleState;
use crate::render::game_frame_times::GameFrameTimes;
use crate::tests::fixtures::create_lent;
use crate::tools::devtools::game_items_panel::GameItemsPanel;
use crate::tools::devtools::game_panel_ask::GamePanelAsk;
use crate::tools::devtools::game_panel_source::GamePanelSource;

fn catalog() -> Arc<GameItemCatalog> {
  Arc::new(GameItemCatalog::of(vec![GameCatalogItem {
    section: String::from("medkit"),
    category: GameItemCategory::Medicine,
    class: String::from("II_MEDKI"),
    name: String::from("Medkit"),
    description: vec![String::from("Heals.")],
    weight: 0.5,
    cost: 300,
    picture: GameItemPicture {
      x: 0,
      y: 0,
      width: 1,
      height: 1,
    },
  }]))
}

#[test]
fn lists_the_hosts_catalog_on_its_shelf_or_says_no_tree_is_mounted() {
  let settings: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let mut panel: GameItemsPanel = GameItemsPanel::default();

  panel.fill(&create_lent(&settings, &frame_times));

  assert!(panel.get_view_mut().get_items_mut().absent.is_some());

  let items: Arc<GameItemCatalog> = catalog();

  panel.fill(&crate::tools::devtools::game_panel_context::GamePanelContext {
    items: Some(&items),
    ..create_lent(&settings, &frame_times)
  });

  let shown: &mut DevtoolsItems = panel.get_view_mut().get_items_mut();

  assert_eq!(shown.absent, None);
  assert_eq!(shown.items.len(), 1);
  assert_eq!(shown.categories[shown.items[0].category], "Medicine");
  assert_eq!(shown.items[0].brief, "0.50 kg, 300 RU");
  assert_eq!(shown.items[0].details, ["class II_MEDKI", "Heals."]);
  assert_eq!(shown.items[0].cells, [1, 1]);
  assert_eq!(
    shown.give_refusal.as_deref(),
    Some(GameConsoleState::NO_GAME),
    "no game takes a give"
  );
}

#[test]
fn gives_as_many_give_lines_as_counted() {
  let settings: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let items: Arc<GameItemCatalog> = catalog();
  let mut panel: GameItemsPanel = GameItemsPanel::default();

  panel.fill(&crate::tools::devtools::game_panel_context::GamePanelContext {
    items: Some(&items),
    ..create_lent(&settings, &frame_times)
  });
  panel
    .get_view_mut()
    .get_items_mut()
    .ask(DevtoolsItemsRequest::Give { item: 0, count: 2 });

  assert_eq!(
    panel.take_asks(),
    [
      GamePanelAsk::Console(String::from("inventory give medkit")),
      GamePanelAsk::Console(String::from("inventory give medkit"))
    ]
  );
}
