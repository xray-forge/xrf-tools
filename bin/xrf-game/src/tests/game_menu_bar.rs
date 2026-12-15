use std::collections::BTreeSet;
use std::time::Instant;

use xrf_game_console::ConsoleReply;
use xrf_game_devtools::{DevtoolsMenu, DevtoolsMenuItem, DevtoolsPanelKind};
use xrf_game_loop::{LoopPace, LoopPauseReason};
use xrf_game_movement::MovementCamera;
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_game_state::GamePauseReason;

use crate::console::game_console::GameConsole;
use crate::input::game_window_input::GameWindowInput;
use crate::layer::game_extensions::GameExtensions;
use crate::tests::fixtures::{NOTHING_DRAWN, console, extensions, lend_play, panels};
use crate::tools::devtools::game_menu_bar::GameMenuBar;
use crate::tools::devtools::game_menu_bar_context::GameMenuBarContext;
use crate::tools::devtools::game_panel_ask::GamePanelAsk;
use crate::tools::draw::commands::game_draw_command::GameDrawCommand;
use crate::tools::draw::commands::game_view_debug_command::GameViewDebugCommand;
use crate::tools::draw::game_debug_view::GameDebugView;
use crate::tools::draw::game_draw_kind::GameDrawKind;
use crate::view::game_free_flight::GameFreeFlight;
use crate::view::game_view_target::GameViewTarget;

/// Index of the View menu, the last.
const VIEW: usize = 3;

/// Index of the first View menu picture, after the free camera and every draw kind.
const PICTURES: usize = 1 + GameDrawKind::ALL.len();

/// Fills the bar menus for `open` with no game running.
fn fill(menu_bar: &mut GameMenuBar, open: &BTreeSet<DevtoolsPanelKind>) -> Vec<DevtoolsMenu> {
  fill_paced(menu_bar, open, None)
}

/// Fills the bar menus for `open` and a running game `pace`, with nothing drawn, the normal picture, the actor view and
/// window input playing.
fn fill_paced(
  menu_bar: &mut GameMenuBar,
  open: &BTreeSet<DevtoolsPanelKind>,
  pace: Option<&LoopPace>,
) -> Vec<DevtoolsMenu> {
  fill_context(
    menu_bar,
    &GameMenuBarContext {
      open,
      drawn: &NOTHING_DRAWN,
      debug_view: GameDebugView::Final,
      pace,
      view_target: &GameViewTarget::Actor,
      is_window_input: true,
    },
  )
}

/// Fills the bar menus from `lent`.
fn fill_context(menu_bar: &mut GameMenuBar, context: &GameMenuBarContext<'_>) -> Vec<DevtoolsMenu> {
  menu_bar.fill(context);
  menu_bar.lend_menu_bar().get_menus().to_vec()
}

/// Creates a bar lend with nothing open, drawn or running, the normal picture and the actor view.
fn lend_nothing<'a>(view_target: &'a GameViewTarget) -> GameMenuBarContext<'a> {
  GameMenuBarContext {
    open: &NO_PANELS,
    drawn: &NOTHING_DRAWN,
    debug_view: GameDebugView::Final,
    pace: None,
    view_target,
    is_window_input: true,
  }
}

/// No panel open.
static NO_PANELS: BTreeSet<DevtoolsPanelKind> = BTreeSet::new();

/// Returns the labels of checked items in `menu`.
fn get_checked(menu: &DevtoolsMenu) -> Vec<&str> {
  menu
    .items
    .iter()
    .filter(|item| item.is_checked)
    .map(|item| item.label.as_str())
    .collect()
}

/// Returns the item lines of `menu` in order.
fn get_lines(menu: &DevtoolsMenu) -> Vec<&str> {
  menu.items.iter().map(|item| item.line.as_str()).collect()
}

/// Runs `line` in `console` over `extensions` and returns its first line.
fn run(console: &mut GameConsole, extensions: &mut GameExtensions, line: &str) -> String {
  let mut store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let mut window_input: GameWindowInput = GameWindowInput::default();
  let ConsoleReply::Now(answer) = console.execute(lend_play(&mut store, extensions, &mut window_input), None, line)
  else {
    panic!("'{line}' answered later");
  };

  answer.lines[0].clone()
}

#[test]
fn lists_every_panel_marking_the_open_and_asking_to_toggle_each() {
  let mut menu_bar: GameMenuBar = GameMenuBar::default();
  let menus: Vec<DevtoolsMenu> = fill(&mut menu_bar, &BTreeSet::from([DevtoolsPanelKind::Alife]));

  assert_eq!(
    menus.iter().map(|menu| menu.title.as_str()).collect::<Vec<_>>(),
    ["General", "Panels", "Time", "View"],
    "no menu of its own lists what is drawn"
  );
  assert_eq!(
    get_lines(&menus[0]),
    [
      "settings save",
      "window_input off",
      "screenshot clean",
      "screenshot tools",
      "quit"
    ]
  );
  assert_eq!(get_checked(&menus[0]), ["Window input"]);
  assert_eq!(menus[1].items.len(), DevtoolsPanelKind::ALL.len());
  assert_eq!(get_checked(&menus[1]), ["A-Life"]);
  assert_eq!(
    get_lines(&menus[1]),
    [
      "panel graphics on",
      "panel alife off",
      "panel weather on",
      "panel inspector on",
      "panel audio on",
      "panel items on"
    ],
    "the weather, inspector, audio and items panels listed through their kinds alone"
  );
}

#[test]
fn makes_its_menus_again_whenever_anything_they_show_changes_and_back() {
  let actor: GameViewTarget = GameViewTarget::Actor;
  let flying: GameViewTarget =
    GameViewTarget::FreeCamera(GameFreeFlight::new(MovementCamera::default(), Instant::now()));
  let open: BTreeSet<DevtoolsPanelKind> = BTreeSet::from([DevtoolsPanelKind::Audio]);
  let drawn: BTreeSet<GameDrawKind> = BTreeSet::from([GameDrawKind::Graph]);
  let still: LoopPace = LoopPace::Paused {
    tick: 10,
    holds: vec![GamePauseReason::DEVELOPER],
  };
  let base: GameMenuBarContext<'_> = lend_nothing(&actor);
  let changes: [GameMenuBarContext<'_>; 6] = [
    GameMenuBarContext { open: &open, ..base },
    GameMenuBarContext { drawn: &drawn, ..base },
    GameMenuBarContext {
      debug_view: GameDebugView::AiLinks,
      ..base
    },
    GameMenuBarContext {
      pace: Some(&still),
      ..base
    },
    GameMenuBarContext {
      view_target: &flying,
      ..base
    },
    GameMenuBarContext {
      is_window_input: false,
      ..base
    },
  ];
  let mut menu_bar: GameMenuBar = GameMenuBar::default();
  let shown: Vec<DevtoolsMenu> = fill_context(&mut menu_bar, &base);

  // Each thing the bar is lent shows in it, so a fill after any change hands it new menus, and one after the change
  // is undone hands the first back: nothing cached apart from the menus themselves can go stale.
  for (index, changed) in changes.iter().enumerate() {
    assert_ne!(fill_context(&mut menu_bar, changed), shown, "change {index}");
    assert_eq!(fill_context(&mut menu_bar, &base), shown, "change {index} undone");
  }
}

#[test]
fn marks_again_once_the_open_panels_change() {
  let mut menu_bar: GameMenuBar = GameMenuBar::default();

  fill(&mut menu_bar, &BTreeSet::new());

  let menus: Vec<DevtoolsMenu> = fill(&mut menu_bar, &BTreeSet::from([DevtoolsPanelKind::Graphics]));

  assert_eq!(get_checked(&menus[1]), ["Graphics"]);
}

#[test]
fn offers_the_pause_marked_while_the_developer_holds_the_game_and_steps_under_it() {
  let mut menu_bar: GameMenuBar = GameMenuBar::default();
  let open: BTreeSet<DevtoolsPanelKind> = BTreeSet::new();
  let menus: Vec<DevtoolsMenu> = fill_paced(&mut menu_bar, &open, Some(&LoopPace::Running));

  assert_eq!(menus[2].title, "Time");
  assert_eq!(get_lines(&menus[2]), ["pause on", "step 1", "step 10", "step 100"]);
  assert!(get_checked(&menus[2]).is_empty());

  // Made again once the developer's pause holds the game still, a click then letting it go.
  let still: Vec<DevtoolsMenu> = fill_paced(
    &mut menu_bar,
    &open,
    Some(&LoopPace::Paused {
      tick: 4210,
      holds: vec![GamePauseReason::DEVELOPER],
    }),
  );

  assert_eq!(get_checked(&still[2]), ["Pause"]);
  assert_eq!(get_lines(&still[2])[0], "pause off");

  // Stepping, the game moves: a click stops the step where it stands, as Escape does.
  let stepping: Vec<DevtoolsMenu> = fill_paced(
    &mut menu_bar,
    &open,
    Some(&LoopPace::Stepping {
      until: 4220,
      holds: vec![GamePauseReason::DEVELOPER],
    }),
  );

  assert!(get_checked(&stepping[2]).is_empty());
  assert_eq!(get_lines(&stepping[2])[0], "pause on");

  // Another's hold is not the developer's pause to let go.
  let menu: LoopPace = LoopPace::Paused {
    tick: 4210,
    holds: vec![LoopPauseReason::new("menu")],
  };

  assert_eq!(
    get_lines(&fill_paced(&mut menu_bar, &open, Some(&menu))[2])[0],
    "pause on"
  );
}

#[test]
fn marks_the_free_camera_in_the_view_menu_while_it_flies() {
  let mut menu_bar: GameMenuBar = GameMenuBar::default();
  let open: BTreeSet<DevtoolsPanelKind> = BTreeSet::new();
  let following: Vec<DevtoolsMenu> = fill(&mut menu_bar, &open);

  assert_eq!(following[VIEW].title, "View");
  assert_eq!(get_lines(&following[VIEW])[0], "camera free on");
  assert_eq!(get_checked(&following[VIEW]), ["Normal picture"]);

  let flying: GameViewTarget =
    GameViewTarget::FreeCamera(GameFreeFlight::new(MovementCamera::default(), Instant::now()));
  let menus: Vec<DevtoolsMenu> = fill_context(&mut menu_bar, &lend_nothing(&flying));

  assert_eq!(get_checked(&menus[VIEW]), ["Free camera", "Normal picture"]);
  assert_eq!(get_lines(&menus[VIEW])[0], "camera free off");
  assert_eq!(
    get_checked(&fill(&mut menu_bar, &open)[VIEW]),
    ["Normal picture"],
    "made again as the flight ends"
  );
}

#[test]
fn lists_the_free_camera_then_every_kind_in_the_view_menu_each_checked_as_it_is_on_and_asking_to_switch() {
  let mut menu_bar: GameMenuBar = GameMenuBar::default();
  let flying: GameViewTarget =
    GameViewTarget::FreeCamera(GameFreeFlight::new(MovementCamera::default(), Instant::now()));
  let drawn: BTreeSet<GameDrawKind> = BTreeSet::from([GameDrawKind::Squads, GameDrawKind::Switch]);
  let menus: Vec<DevtoolsMenu> = fill_context(
    &mut menu_bar,
    &GameMenuBarContext {
      drawn: &drawn,
      ..lend_nothing(&flying)
    },
  );
  let view: &DevtoolsMenu = &menus[VIEW];

  assert_eq!(view.title, "View");
  assert_eq!(
    get_checked(view),
    ["Free camera", "Squads", "Switch distances", "Normal picture"]
  );
  assert_eq!(
    get_lines(view)[..PICTURES],
    [
      "camera free off",
      "draw squads off",
      "draw smarts on",
      "draw switch off",
      "draw graph on",
      "draw volumes on",
      "draw ladders on"
    ]
  );
}

#[test]
fn offers_in_the_view_menu_each_kind_the_kinds_list_with_no_entry_of_its_own() {
  let mut menu_bar: GameMenuBar = GameMenuBar::default();
  let actor: GameViewTarget = GameViewTarget::Actor;
  let drawn: BTreeSet<GameDrawKind> = BTreeSet::from([GameDrawKind::Graph]);
  let menus: Vec<DevtoolsMenu> = fill_context(
    &mut menu_bar,
    &GameMenuBarContext {
      drawn: &drawn,
      ..lend_nothing(&actor)
    },
  );
  let offered: Vec<DevtoolsMenuItem> = menus[VIEW].items[1..PICTURES].to_vec();
  let listed: Vec<DevtoolsMenuItem> = GameDrawKind::ALL
    .into_iter()
    .enumerate()
    .map(|(index, kind)| {
      let is_drawn: bool = drawn.contains(&kind);

      DevtoolsMenuItem {
        is_checked: is_drawn,
        is_group_start: index == 0,
        ..DevtoolsMenuItem::new(
          kind.get_title(),
          GameDrawCommand::create_switch_line(kind, !is_drawn).expect("a draw line in its bounds"),
        )
      }
    })
    .collect();

  assert_eq!(
    offered, listed,
    "every kind of the list, in its order, and nothing else"
  );
}

#[test]
fn offers_in_the_view_menu_each_picture_the_views_list_offers_as_a_group_of_its_own() {
  let mut menu_bar: GameMenuBar = GameMenuBar::default();
  let actor: GameViewTarget = GameViewTarget::Actor;
  let menus: Vec<DevtoolsMenu> = fill_context(&mut menu_bar, &lend_nothing(&actor));
  let offered: Vec<DevtoolsMenuItem> = menus[VIEW].items[PICTURES..].to_vec();
  let listed: Vec<DevtoolsMenuItem> = GameDebugView::ALL
    .into_iter()
    .filter(|view| view.is_offered())
    .enumerate()
    .map(|(index, view)| DevtoolsMenuItem {
      is_checked: view == GameDebugView::Final,
      is_group_start: index == 0,
      ..DevtoolsMenuItem::new(
        view.get_title(),
        GameViewDebugCommand::create_view_line(view).expect("a view line in its bounds"),
      )
    })
    .collect();

  assert_eq!(
    offered, listed,
    "every offered view of the list, in its order, and nothing else"
  );
  assert_eq!(
    menus[VIEW]
      .items
      .iter()
      .filter(|item| item.is_group_start)
      .map(|item| item.label.as_str())
      .collect::<Vec<&str>>(),
    ["Squads", "Normal picture"],
    "the kinds and the pictures each begin a group"
  );
  assert_eq!(
    get_lines(&menus[VIEW])[PICTURES..PICTURES + 4],
    [
      "view debug off",
      "view debug ai_links",
      "view debug ai_high_cover",
      "view debug ai_low_cover"
    ],
    "the normal picture, then the AI map's three"
  );
}

#[test]
fn checks_the_picture_shown_alone_a_click_on_it_going_back_to_the_normal_picture() {
  let mut menu_bar: GameMenuBar = GameMenuBar::default();
  let actor: GameViewTarget = GameViewTarget::Actor;
  let menus: Vec<DevtoolsMenu> = fill_context(
    &mut menu_bar,
    &GameMenuBarContext {
      debug_view: GameDebugView::AiLinks,
      ..lend_nothing(&actor)
    },
  );
  let pictures: &[DevtoolsMenuItem] = &menus[VIEW].items[PICTURES..];

  assert_eq!(
    get_checked(&menus[VIEW]),
    ["AI map: missing links"],
    "one picture at a time"
  );
  assert_eq!(
    pictures[0].line, "view debug off",
    "the normal picture brings itself back"
  );
  assert_eq!(
    pictures[1].line, "view debug off",
    "the one shown, chosen again, goes back"
  );
  assert_eq!(pictures[2].line, "view debug ai_high_cover", "another shows itself");
}

#[test]
fn runs_a_view_menu_kind_through_the_console_drawing_it() {
  let mut menu_bar: GameMenuBar = GameMenuBar::default();
  let mut extensions: GameExtensions = extensions();
  let mut console: GameConsole = console();
  let menus: Vec<DevtoolsMenu> = fill(&mut menu_bar, &BTreeSet::new());

  menu_bar.lend_menu_bar().ask(menus[VIEW].items[2].line.clone());

  let asks: Vec<GamePanelAsk> = menu_bar.take_asks();

  assert_eq!(asks, [GamePanelAsk::Console(String::from("draw smarts on"))]);

  for GamePanelAsk::Console(line) in asks {
    assert_eq!(run(&mut console, &mut extensions, &line), "draw smarts on");
  }

  assert_eq!(panels(&extensions).get_drawn(), &BTreeSet::from([GameDrawKind::Smarts]));

  let actor: GameViewTarget = GameViewTarget::Actor;
  let menus: Vec<DevtoolsMenu> = fill_context(
    &mut menu_bar,
    &GameMenuBarContext {
      drawn: panels(&extensions).get_drawn(),
      ..lend_nothing(&actor)
    },
  );

  assert_eq!(
    get_checked(&menus[VIEW]),
    ["Smart terrains", "Normal picture"],
    "checked once drawn"
  );
}

#[test]
fn runs_a_view_menu_picture_through_the_console_and_goes_back_on_choosing_it_again() {
  let mut menu_bar: GameMenuBar = GameMenuBar::default();
  let mut extensions: GameExtensions = extensions();
  let mut console: GameConsole = console();
  let actor: GameViewTarget = GameViewTarget::Actor;
  let mut choose = |menu_bar: &mut GameMenuBar, extensions: &mut GameExtensions, label: &str| -> Vec<DevtoolsMenu> {
    let menus: Vec<DevtoolsMenu> = fill_context(
      menu_bar,
      &GameMenuBarContext {
        debug_view: panels(extensions).get_debug_view(),
        ..lend_nothing(&actor)
      },
    );
    let item: &DevtoolsMenuItem = menus[VIEW]
      .items
      .iter()
      .find(|item| item.label == label)
      .expect("the item");

    menu_bar.lend_menu_bar().ask(item.line.clone());

    for GamePanelAsk::Console(line) in menu_bar.take_asks() {
      run(&mut console, extensions, &line);
    }

    fill_context(
      menu_bar,
      &GameMenuBarContext {
        debug_view: panels(extensions).get_debug_view(),
        ..lend_nothing(&actor)
      },
    )
  };

  let shown: Vec<DevtoolsMenu> = choose(&mut menu_bar, &mut extensions, "AI map: missing links");

  assert_eq!(panels(&extensions).get_debug_view(), GameDebugView::AiLinks);
  assert_eq!(get_checked(&shown[VIEW]), ["AI map: missing links"]);

  let again: Vec<DevtoolsMenu> = choose(&mut menu_bar, &mut extensions, "AI map: missing links");

  assert_eq!(
    panels(&extensions).get_debug_view(),
    GameDebugView::Final,
    "chosen again, it goes"
  );
  assert_eq!(get_checked(&again[VIEW]), ["Normal picture"]);

  choose(&mut menu_bar, &mut extensions, "Albedo");
  choose(&mut menu_bar, &mut extensions, "Normal picture");
  assert_eq!(
    panels(&extensions).get_debug_view(),
    GameDebugView::Final,
    "the normal picture brings itself back"
  );
}

#[test]
fn checks_the_window_input_in_the_general_menu_while_it_plays() {
  let mut menu_bar: GameMenuBar = GameMenuBar::default();
  let open: BTreeSet<DevtoolsPanelKind> = BTreeSet::new();
  let playing: Vec<DevtoolsMenu> = fill(&mut menu_bar, &open);

  assert_eq!(playing[0].title, "General");
  assert_eq!(get_checked(&playing[0]), ["Window input"]);
  assert_eq!(get_lines(&playing[0])[1], "window_input off");

  let actor: GameViewTarget = GameViewTarget::Actor;
  let ignored: Vec<DevtoolsMenu> = fill_context(
    &mut menu_bar,
    &GameMenuBarContext {
      is_window_input: false,
      ..lend_nothing(&actor)
    },
  );

  assert!(get_checked(&ignored[0]).is_empty(), "made again as it goes off");
  assert_eq!(get_lines(&ignored[0])[1], "window_input on");
}

#[test]
fn the_general_menu_offers_both_screenshots_as_the_console_s_lines() {
  let mut menu_bar: GameMenuBar = GameMenuBar::default();
  let menus: Vec<DevtoolsMenu> = fill(&mut menu_bar, &BTreeSet::new());
  let general: &DevtoolsMenu = &menus[0];
  let items: Vec<(&str, &str)> = general
    .items
    .iter()
    .filter(|item| item.label.starts_with("Screenshot"))
    .map(|item| (item.label.as_str(), item.line.as_str()))
    .collect();

  assert_eq!(
    items,
    [
      ("Screenshot", "screenshot clean"),
      ("Screenshot with tools", "screenshot tools")
    ]
  );

  // Clicked with no game running, the console refuses them for that alone.
  let mut console: GameConsole = console();
  let mut extensions: GameExtensions = extensions();

  for (_, line) in items {
    menu_bar.lend_menu_bar().ask(String::from(line));
  }

  for GamePanelAsk::Console(line) in menu_bar.take_asks() {
    assert_eq!(
      run(&mut console, &mut extensions, &line),
      "No game runs: wait for the one opening, or start one with 'start <spawn>'"
    );
  }
}

#[test]
fn hands_each_item_clicked_over_as_its_console_line_which_the_console_runs() {
  let mut menu_bar: GameMenuBar = GameMenuBar::default();
  let mut extensions: GameExtensions = extensions();
  let mut window_input: GameWindowInput = GameWindowInput::default();
  let mut store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let mut console: GameConsole = console();
  let menus: Vec<DevtoolsMenu> = fill(&mut menu_bar, &BTreeSet::new());

  menu_bar.lend_menu_bar().ask(menus[1].items[1].line.clone());
  menu_bar.lend_menu_bar().ask(menus[0].items[1].line.clone());

  let asks: Vec<GamePanelAsk> = menu_bar.take_asks();

  assert_eq!(
    asks,
    [
      GamePanelAsk::Console(String::from("panel alife on")),
      GamePanelAsk::Console(String::from("window_input off"))
    ]
  );
  assert!(menu_bar.take_asks().is_empty(), "taken once");

  let answers: Vec<String> = asks
    .into_iter()
    .map(|GamePanelAsk::Console(line)| {
      let ConsoleReply::Now(answer) =
        console.execute(lend_play(&mut store, &mut extensions, &mut window_input), None, &line)
      else {
        panic!("'{line}' answered later");
      };

      answer.lines[0].clone()
    })
    .collect();

  assert_eq!(answers, ["panel alife open", "window_input off"]);
  assert!(panels(&extensions).is_open(DevtoolsPanelKind::Alife));
  assert!(!window_input.is_playing());
}
