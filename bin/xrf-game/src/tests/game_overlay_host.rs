//! The game's half of the overlay on its host, as the game builds it: the main menu, the player's HUD and screens,
//! their place beside what the tools lend, and all of it with no tools, through the seam's do-nothing hooks alone.

use xrf_game_devtools::{DevtoolsBuild, DevtoolsLayer};
use xrf_game_overlay::{OverlayBuild, OverlayHolds, OverlayHost, OverlayLoading};
use xrf_game_ui::{UiHud, UiInventory, UiMainMenu, UiMainMenuItem, UiSearch};
use xrf_renderer_contract::RenderUiOverlayVertex;

use crate::layer::game_extensions::GameExtensions;
use crate::overlay::game_overlay_content::GameOverlayContent;
use crate::overlay::game_overlay_tools::GameOverlayTools;
use crate::screen::game_player_overlay::GamePlayerOverlay;
use crate::tests::fixtures::OVERLAY_VIEW as VIEW;
use crate::tools::overlay::game_tools_content::GameToolsContent;
use crate::tools::overlay::game_tools_drawer::GameToolsDrawer;

/// Nothing of the game's holding input.
const NONE: OverlayHolds = OverlayHolds {
  is_drawer: false,
  is_tools: false,
  is_screen: false,
  is_menu: false,
};

/// Counts the vertices of the second of two builds of the player's `player` with what `tools` lend, over the game's
/// `holds` on `host`, as egui lays a new area out unseen in its first build.
fn count_player(
  host: &mut OverlayHost,
  tools: &mut dyn GameOverlayTools,
  holds: OverlayHolds,
  player: &mut GamePlayerOverlay,
) -> usize {
  let overlay: OverlayBuild<'_> = OverlayBuild {
    holds,
    ..OverlayBuild::over(VIEW)
  };
  let mut build = |host: &mut OverlayHost| {
    GameOverlayContent {
      tools: tools.lend(),
      main_menu: None,
      saves: None,
      player: Some(&mut *player),
    }
    .build(host, overlay)
  };

  build(host);
  build(host)
    .ui_overlay
    .meshes
    .into_iter()
    .map(|mesh| mesh.vertices.len())
    .sum()
}

/// Creates the main menu with a Start and a Quit button, over a game when `is_over_game`.
fn create_main_menu(is_over_game: bool) -> UiMainMenu {
  let mut menu: UiMainMenu = UiMainMenu::default();

  menu.set_items(
    vec![
      UiMainMenuItem::new("Start", "start all"),
      UiMainMenuItem::new("Quit", "quit"),
    ],
    is_over_game,
  );

  menu
}

#[test]
fn builds_the_main_menu_while_lent_dims_a_game_under_it_and_hides_it_in_tools_mode() {
  let mut host: OverlayHost = OverlayHost::new(GameToolsDrawer::SETUP);
  let menu: OverlayHolds = OverlayHolds { is_menu: true, ..NONE };
  let count = |host: &mut OverlayHost, holds: OverlayHolds, main_menu: Option<&mut UiMainMenu>| {
    let mut main_menu: Option<&mut UiMainMenu> = main_menu;
    let overlay: OverlayBuild<'_> = OverlayBuild {
      holds,
      ..OverlayBuild::over(VIEW)
    };

    GameOverlayContent {
      tools: None,
      main_menu: main_menu.as_deref_mut(),
      saves: None,
      player: None,
    }
    .build(host, overlay);
    GameOverlayContent {
      tools: None,
      main_menu,
      saves: None,
      player: None,
    }
    .build(host, overlay)
    .ui_overlay
    .meshes
    .into_iter()
    .flat_map(|mesh| mesh.vertices)
    .count()
  };
  let mut over_none: UiMainMenu = create_main_menu(false);
  let mut over_game: UiMainMenu = create_main_menu(true);
  let bare: usize = count(&mut host, menu, None);
  let shown: usize = count(&mut host, menu, Some(&mut over_none));

  assert!(shown > bare, "the menu's buttons");
  assert!(
    count(&mut host, menu, Some(&mut over_game)) > shown,
    "and the game dimmed under them"
  );

  let tools: OverlayHolds = OverlayHolds { is_tools: true, ..menu };
  let bare: usize = count(&mut host, tools, None);

  assert_eq!(
    count(&mut host, tools, Some(&mut over_game)),
    bare,
    "tools mode shows the level the menu covers"
  );
}

#[test]
fn paints_the_players_screens_over_the_game_above_the_camera_readout_and_never_over_a_load() {
  let mut host: OverlayHost = OverlayHost::new(GameToolsDrawer::SETUP);
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();
  let camera: [String; 1] = [String::from("x 1.0 y 2.0 z 3.0")];
  let loading: OverlayLoading = OverlayLoading {
    title: String::from("Zaton"),
    detail: String::new(),
    progress: 0.5,
  };
  // Every vertex of the second of two builds, the camera readout lent by the tools, as a new area paints nothing in
  // its first.
  let mut draw_player = |host: &mut OverlayHost, player: &mut GamePlayerOverlay, loading: Option<&OverlayLoading>| {
    let overlay: OverlayBuild<'_> = OverlayBuild {
      loading,
      ..OverlayBuild::over(VIEW)
    };
    let mut build = |host: &mut OverlayHost, player: &mut GamePlayerOverlay| {
      GameOverlayContent {
        tools: Some(Box::new(GameToolsContent {
          devtools: DevtoolsBuild {
            camera: &camera,
            ..DevtoolsBuild::of(&mut layer)
          },
        })),
        main_menu: None,
        saves: None,
        player: Some(player),
      }
      .build(host, overlay)
    };

    build(host, player);
    build(host, player)
      .ui_overlay
      .meshes
      .into_iter()
      .flat_map(|mesh| mesh.vertices)
      .collect::<Vec<RenderUiOverlayVertex>>()
  };
  let mut bare: GamePlayerOverlay = GamePlayerOverlay::default();
  let mut hud: GamePlayerOverlay = GamePlayerOverlay {
    hud: Some(UiHud {
      readout: vec![String::from("30 / 90")],
      ..UiHud::default()
    }),
    ..GamePlayerOverlay::default()
  };
  let plain: usize = draw_player(&mut host, &mut bare, None).len();

  assert!(
    draw_player(&mut host, &mut hud, None).len() > plain,
    "the HUD over the game"
  );

  // What the HUD adds, the camera readout drawn the same in both, stands above the corner the readout takes.
  let under: Vec<RenderUiOverlayVertex> = draw_player(&mut host, &mut bare, None);
  let over: Vec<RenderUiOverlayVertex> = draw_player(&mut host, &mut hud, None);
  let corner: egui::Rect = host.get_work_area().corners.bottom_right.expect("the camera readout");
  let added: Vec<&RenderUiOverlayVertex> = over.iter().filter(|vertex| !under.contains(vertex)).collect();

  assert!(!added.is_empty());
  assert!(
    added.iter().all(|vertex| vertex.position[1] <= corner.top()),
    "the HUD's readout clear of the camera readout at {corner:?}"
  );

  let loaded: usize = draw_player(&mut host, &mut bare, Some(&loading)).len();

  assert_eq!(
    draw_player(&mut host, &mut hud, Some(&loading)).len(),
    loaded,
    "nothing over a load"
  );
}

#[test]
fn builds_the_hud_the_inventory_and_the_search_window_with_no_tools() {
  let mut tools: Box<dyn GameOverlayTools> = Box::new(());
  let mut host: OverlayHost = OverlayHost::new(tools.get_setup());
  let screen: OverlayHolds = OverlayHolds {
    is_screen: true,
    ..NONE
  };

  assert_eq!(
    tools.hold(screen, &GameExtensions::default()),
    screen,
    "no drawer, no tools mode: the game's holds alone"
  );
  assert!(!tools.show_lines(Vec::new()), "no drawer to show lines in");
  assert!(
    tools.lend().is_none(),
    "nothing lent for the top, the corners or the panels"
  );

  let mut bare: GamePlayerOverlay = GamePlayerOverlay::default();
  let plain: usize = count_player(&mut host, tools.as_mut(), NONE, &mut bare);
  let mut hud: GamePlayerOverlay = GamePlayerOverlay {
    hud: Some(UiHud {
      readout: vec![String::from("30 / 90")],
      ..UiHud::default()
    }),
    ..GamePlayerOverlay::default()
  };
  let mut inventory: GamePlayerOverlay = GamePlayerOverlay {
    inventory: Some(UiInventory::default()),
    ..GamePlayerOverlay::default()
  };
  let mut search: GamePlayerOverlay = GamePlayerOverlay {
    search: Some(UiSearch::default()),
    ..GamePlayerOverlay::default()
  };

  assert!(
    count_player(&mut host, tools.as_mut(), NONE, &mut hud) > plain,
    "the HUD"
  );
  assert!(
    count_player(&mut host, tools.as_mut(), NONE, &mut inventory) > plain,
    "the inventory window"
  );
  assert!(
    count_player(&mut host, tools.as_mut(), NONE, &mut search) > plain,
    "the search window"
  );
}
