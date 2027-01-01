//! Items panel: the listed catalog and the lines of a Give.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use xrf_game_contract::ItemType;
use xrf_game_devtools::{DevtoolsItems, DevtoolsItemsRequest};
use xrf_game_loop::{GameLoop, LoopSession};
use xrf_game_objects::EntityName;
use xrf_game_presentation::{GameCatalogItem, GameFrameTimes, GameItemCatalog};
use xrf_game_server::GameServerLine;
use xrf_game_settings::{GameLoadedSettings, GameSettingsStore};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::{player_id, start_loop, state};
use xrf_icon_renderer::{IconRenderConfig, IconView};
use xrf_item::{Item, ItemCategory, ItemCells, ItemIcon, ItemIconRender, ItemIconSource};
use xrf_math::Rect;

use crate::devtools::game_items_panel::GameItemsPanel;
use crate::devtools::game_panel_request::GamePanelRequest;
use crate::devtools::game_panel_source::GamePanelSource;
use crate::tests::fixtures::create_lent;

fn catalog() -> Arc<GameItemCatalog> {
  Arc::new(GameItemCatalog::of(vec![GameCatalogItem {
    entity: EntityName::new("medkit"),
    item: Item {
      section: String::from("medkit"),
      category: ItemCategory::Medicine,
      icon: ItemIcon {
        cells: ItemCells { columns: 1, rows: 1 },
        source: ItemIconSource::Sheet {
          cells: Rect::new(0, 0, 1, 1),
        },
      },
      visual: None,
      icon_render: ItemIconRender::Category,
      addons: None,
      light_color: None,
    },
    render: Some(IconRenderConfig::from(IconView::SMALL)),
    hidden_nodes: Vec::new(),
    r#type: ItemType::Consumable,
    name: String::from("Medkit"),
    description: vec![String::from("Heals.")],
    weight: 0.5,
    cost: 300,
  }]))
}

#[test]
fn lists_the_hosts_catalog_on_its_shelf_or_says_no_tree_is_mounted() {
  let settings: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let mut panel: GameItemsPanel = GameItemsPanel::default();

  panel.fill(&create_lent(&settings, &frame_times));

  assert!(panel.get_view_mut().get_items_mut().absent.is_some());

  let items: Arc<GameItemCatalog> = catalog();

  panel.fill(&crate::devtools::game_panel_context::GamePanelContext {
    items: Some(&items),
    ..create_lent(&settings, &frame_times)
  });

  let shown: &mut DevtoolsItems = panel.get_view_mut().get_items_mut();

  assert_eq!(shown.absent, None);
  assert_eq!(shown.items.len(), 1);
  assert_eq!(shown.categories[shown.items[0].category], "Medicine");
  assert_eq!(shown.items[0].brief, "0.50 kg, 300 RU");
  assert_eq!(shown.items[0].details, ["type consumable", "Heals."]);
  assert_eq!(shown.items[0].cells, [1, 1]);
  assert_eq!(
    shown.give_refusal.as_deref(),
    Some(GameServerLine::NO_GAME),
    "no game takes a give"
  );
}

#[test]
fn gives_as_many_give_lines_as_counted() {
  let settings: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let items: Arc<GameItemCatalog> = catalog();
  let game: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let mut panel: GameItemsPanel = GameItemsPanel::default();

  while game.get_snapshots().get_latest().is_none() {
    std::thread::sleep(Duration::from_millis(1));
  }

  panel.fill(&crate::devtools::game_panel_context::GamePanelContext {
    items: Some(&items),
    game_loop: Some(&game),
    ..create_lent(&settings, &frame_times)
  });
  panel
    .get_view_mut()
    .get_items_mut()
    .ask(DevtoolsItemsRequest::Give { item: 0, count: 2 });

  let line: String = format!("action give_item {} medkit", player_id().get_raw());

  assert_eq!(
    panel.take_requests(),
    [GamePanelRequest::Console(line.clone()), GamePanelRequest::Console(line)]
  );
}
