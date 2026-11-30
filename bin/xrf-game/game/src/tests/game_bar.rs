use std::collections::BTreeSet;
use std::time::Instant;

use xrf_game_console::ConsoleReply;
use xrf_game_developer::{DeveloperMenu, DeveloperPanelKind};
use xrf_game_loop::{LoopPace, LoopPauseReason};
use xrf_game_movement::MovementCamera;
use xrf_game_settings::{GameSettings, GameSettingsStore};

use crate::console::game_console::GameConsole;
use crate::developer::game_bar::GameBar;
use crate::developer::game_panel_ask::GamePanelAsk;
use crate::developer::game_panels::GamePanels;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::input::game_window_input::GameWindowInput;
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
  bar.fill(open, &BTreeSet::new(), pace, &GameFollowed::Actor, true);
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
    ["General", "Panels", "Draw", "Time", "View"]
  );
  assert_eq!(get_lines(&menus[0]), ["save", "window_input off", "quit"]);
  assert_eq!(get_checked(&menus[0]), ["Window input"]);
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

  assert_eq!(menus[3].title, "Time");
  assert_eq!(get_lines(&menus[3]), ["pause on", "step 1", "step 10", "step 100"]);
  assert!(get_checked(&menus[3]).is_empty());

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

    assert_eq!(get_checked(&menus[3]), ["Pause"]);
    assert_eq!(get_lines(&menus[3])[0], "pause off");
  }

  // Another's hold is not the developer's pause to let go.
  let menu: LoopPace = LoopPace::Paused {
    tick: 4210,
    holds: vec![LoopPauseReason::new("menu")],
  };

  assert_eq!(get_lines(&fill_paced(&mut bar, &open, Some(&menu))[3])[0], "pause on");
}

#[test]
fn marks_the_free_camera_in_the_view_menu_while_it_flies() {
  let mut bar: GameBar = GameBar::default();
  let open: BTreeSet<DeveloperPanelKind> = BTreeSet::new();
  let following: Vec<DeveloperMenu> = fill(&mut bar, &open);

  assert_eq!(following[4].title, "View");
  assert_eq!(get_lines(&following[4]), ["free_camera on"]);
  assert!(get_checked(&following[4]).is_empty());

  let flight: GameFreeFlight = GameFreeFlight::new(MovementCamera::default(), Instant::now());

  bar.fill(&open, &BTreeSet::new(), None, &GameFollowed::FreeCamera(flight), true);

  let flying: Vec<DeveloperMenu> = bar.lend_bar().get_menus().to_vec();

  assert_eq!(get_checked(&flying[4]), ["Free camera"]);
  assert_eq!(get_lines(&flying[4]), ["free_camera off"]);
  assert!(
    get_checked(&fill(&mut bar, &open)[4]).is_empty(),
    "made again as the flight ends"
  );
}

#[test]
fn checks_the_drawn_kinds_in_the_draw_menu_each_asking_to_switch() {
  let mut bar: GameBar = GameBar::default();
  let open: BTreeSet<DeveloperPanelKind> = BTreeSet::new();
  let nothing: Vec<DeveloperMenu> = fill(&mut bar, &open);

  assert_eq!(nothing[2].title, "Draw");
  assert!(get_checked(&nothing[2]).is_empty());

  bar.fill(
    &open,
    &BTreeSet::from([GameDrawKind::Squads, GameDrawKind::Switch]),
    None,
    &GameFollowed::Actor,
    true,
  );

  let drawing: Vec<DeveloperMenu> = bar.lend_bar().get_menus().to_vec();

  assert_eq!(get_checked(&drawing[2]), ["Squads", "Switch distances"]);
  assert_eq!(
    get_lines(&drawing[2]),
    [
      "draw squads off",
      "draw smarts on",
      "draw switch off",
      "draw graph on",
      "draw volumes on"
    ]
  );
}

#[test]
fn checks_the_window_input_in_the_general_menu_while_it_plays() {
  let mut bar: GameBar = GameBar::default();
  let open: BTreeSet<DeveloperPanelKind> = BTreeSet::new();
  let playing: Vec<DeveloperMenu> = fill(&mut bar, &open);

  assert_eq!(playing[0].title, "General");
  assert_eq!(get_checked(&playing[0]), ["Window input"]);
  assert_eq!(get_lines(&playing[0])[1], "window_input off");

  bar.fill(&open, &BTreeSet::new(), None, &GameFollowed::Actor, false);

  let ignored: Vec<DeveloperMenu> = bar.lend_bar().get_menus().to_vec();

  assert!(get_checked(&ignored[0]).is_empty(), "made again as it goes off");
  assert_eq!(get_lines(&ignored[0])[1], "window_input on");
}

#[test]
fn hands_each_item_clicked_over_as_its_console_line_which_the_console_runs() {
  let mut bar: GameBar = GameBar::default();
  let mut store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let mut panels: GamePanels = GamePanels::default();
  let mut window_input: GameWindowInput = GameWindowInput::default();
  let mut console: GameConsole = console();
  let menus: Vec<DeveloperMenu> = fill(&mut bar, &BTreeSet::new());

  bar.lend_bar().ask(menus[1].items[1].line.clone());
  bar.lend_bar().ask(menus[0].items[1].line.clone());

  let asks: Vec<GamePanelAsk> = bar.take_asks();

  assert_eq!(
    asks,
    [
      GamePanelAsk::Console(String::from("panel alife on")),
      GamePanelAsk::Console(String::from("window_input off"))
    ]
  );
  assert!(bar.take_asks().is_empty(), "taken once");

  let answers: Vec<String> = asks
    .into_iter()
    .map(|GamePanelAsk::Console(line)| {
      let ConsoleReply::Now(answer) = console.execute(&mut store, &mut panels, &mut window_input, None, &line) else {
        panic!("'{line}' answered later");
      };

      answer.lines[0].clone()
    })
    .collect();

  assert_eq!(answers, ["panel alife open", "window_input off"]);
  assert!(panels.is_open(DeveloperPanelKind::Alife));
  assert!(!window_input.is_playing());
}
