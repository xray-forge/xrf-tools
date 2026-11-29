use std::collections::BTreeSet;
use std::time::Instant;

use xrf_game_console::ConsoleReply;
use xrf_game_developer::{DeveloperMenu, DeveloperMenuItem, DeveloperPanelKind};
use xrf_game_loop::{LoopPace, LoopPauseReason};
use xrf_game_movement::MovementCamera;
use xrf_game_settings::{GameSettings, GameSettingsStore};

use crate::console::game_console::GameConsole;
use crate::developer::game_bar::GameBar;
use crate::developer::game_panel_ask::GamePanelAsk;
use crate::developer::game_panels::GamePanels;
use crate::state::game_pause_reason::GamePauseReason;
use crate::tests::fixtures::console;
use crate::view::game_followed::GameFollowed;
use crate::view::game_free_flight::GameFreeFlight;

/// The bar's menus filled for `open`, no game running.
fn fill(bar: &mut GameBar, open: &BTreeSet<DeveloperPanelKind>) -> Vec<DeveloperMenu> {
  fill_paced(bar, open, None)
}

/// The bar's menus filled for `open` and a running game's `pace`, the view following the actor.
fn fill_paced(bar: &mut GameBar, open: &BTreeSet<DeveloperPanelKind>, pace: Option<&LoopPace>) -> Vec<DeveloperMenu> {
  bar.fill(open, pace, &GameFollowed::Actor);
  bar.lend_bar().get_menus().to_vec()
}

/// The labels of `menu`'s items that are marked.
fn get_checked(menu: &DeveloperMenu) -> Vec<&str> {
  menu
    .items
    .iter()
    .filter(|item| item.is_checked)
    .map(|item| item.label.as_str())
    .collect()
}

/// The lines of `menu`'s items, in order.
fn get_lines(menu: &DeveloperMenu) -> Vec<&str> {
  menu.items.iter().map(|item| item.line.as_str()).collect()
}

#[test]
fn lists_every_panel_marking_the_open_and_asking_to_toggle_each() {
  let mut bar: GameBar = GameBar::default();
  let menus: Vec<DeveloperMenu> = fill(&mut bar, &BTreeSet::from([DeveloperPanelKind::Alife]));

  assert_eq!(
    menus.iter().map(|menu| menu.title.as_str()).collect::<Vec<_>>(),
    ["General", "Panels", "Time", "View"]
  );
  assert_eq!(get_lines(&menus[0]), ["save", "quit"]);
  assert!(get_checked(&menus[0]).is_empty());
  assert_eq!(menus[1].items.len(), DeveloperPanelKind::ALL.len());
  assert_eq!(get_checked(&menus[1]), ["A-Life"]);
  assert_eq!(
    get_lines(&menus[1]),
    [
      "panel graphics on",
      "panel alife off",
      "panel weather on",
      "panel inspector on",
      "panel audio on"
    ],
    "the weather, inspector and audio panels listed through their kinds alone"
  );
}

#[test]
fn marks_again_once_the_open_panels_change() {
  let mut bar: GameBar = GameBar::default();

  fill(&mut bar, &BTreeSet::new());

  let menus: Vec<DeveloperMenu> = fill(&mut bar, &BTreeSet::from([DeveloperPanelKind::Graphics]));

  assert_eq!(get_checked(&menus[1]), ["Graphics"]);
}

#[test]
fn offers_the_pause_marked_while_the_developer_holds_the_game_and_steps_under_it() {
  let mut bar: GameBar = GameBar::default();
  let open: BTreeSet<DeveloperPanelKind> = BTreeSet::new();
  let menus: Vec<DeveloperMenu> = fill_paced(&mut bar, &open, Some(&LoopPace::Running));

  assert_eq!(menus[2].title, "Time");
  assert_eq!(get_lines(&menus[2]), ["pause on", "step 1", "step 10", "step 100"]);
  assert!(get_checked(&menus[2]).is_empty());

  // Made again once the developer's pause holds, stepping or still, a click then letting it go.
  for pace in [
    LoopPace::Paused {
      tick: 4210,
      holds: vec![GamePauseReason::DEVELOPER],
    },
    LoopPace::Stepping {
      until: 4220,
      holds: vec![GamePauseReason::DEVELOPER],
    },
  ] {
    let menus: Vec<DeveloperMenu> = fill_paced(&mut bar, &open, Some(&pace));

    assert_eq!(get_checked(&menus[2]), ["Pause"]);
    assert_eq!(get_lines(&menus[2])[0], "pause off");
  }

  // Another's hold is not the developer's pause to let go.
  let menu: LoopPace = LoopPace::Paused {
    tick: 4210,
    holds: vec![LoopPauseReason::new("menu")],
  };

  assert_eq!(get_lines(&fill_paced(&mut bar, &open, Some(&menu))[2])[0], "pause on");
}

#[test]
fn marks_the_free_camera_in_the_view_menu_while_it_flies() {
  let mut bar: GameBar = GameBar::default();
  let open: BTreeSet<DeveloperPanelKind> = BTreeSet::new();
  let following: Vec<DeveloperMenu> = fill(&mut bar, &open);

  assert_eq!(following[3].title, "View");
  assert_eq!(get_lines(&following[3]), ["free_camera on"]);
  assert!(get_checked(&following[3]).is_empty());

  let flight: GameFreeFlight = GameFreeFlight::new(MovementCamera::default(), Instant::now());

  bar.fill(&open, None, &GameFollowed::FreeCamera(flight));

  let flying: Vec<DeveloperMenu> = bar.lend_bar().get_menus().to_vec();

  assert_eq!(get_checked(&flying[3]), ["Free camera"]);
  assert_eq!(get_lines(&flying[3]), ["free_camera off"]);
  assert!(
    get_checked(&fill(&mut bar, &open)[3]).is_empty(),
    "made again as the flight ends"
  );
}

#[test]
fn hands_each_item_clicked_over_as_its_console_line_which_the_console_runs() {
  let mut bar: GameBar = GameBar::default();
  let mut store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let mut panels: GamePanels = GamePanels::default();
  let mut console: GameConsole = console();
  let menus: Vec<DeveloperMenu> = fill(&mut bar, &BTreeSet::new());
  let alife: &DeveloperMenuItem = &menus[1].items[1];

  bar.lend_bar().ask(alife.line.clone());

  let asks: Vec<GamePanelAsk> = bar.take_asks();

  assert_eq!(asks, [GamePanelAsk::Console(String::from("panel alife on"))]);
  assert!(bar.take_asks().is_empty(), "taken once");

  for GamePanelAsk::Console(line) in asks {
    let ConsoleReply::Now(answer) = console.execute(&mut store, &mut panels, None, &line) else {
      panic!("'{line}' answered later");
    };

    assert_eq!(answer.lines, ["panel alife open"]);
  }

  assert!(panels.is_open(DeveloperPanelKind::Alife));
}
