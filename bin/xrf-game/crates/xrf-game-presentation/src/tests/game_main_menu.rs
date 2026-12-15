//! The main menu's game side: its Start and New game start at the difficulty its difficulty button names, the
//! stalker's until the button steps it on.

use std::sync::Arc;

use xrf_game_command::CommandDeclaration;
use xrf_game_console::ConsoleReply;
use xrf_game_contract::Difficulty;
use xrf_game_overlay::OverlayImages;
use xrf_game_state::{GameLoadSource, GameRules};
use xrf_game_ui::{UiMainMenuAsk, UiMainMenuItem};

use crate::console::commands::play::game_start_command::GameStartCommand;
use crate::console::game_console::GameConsole;
use crate::console::game_console_effect::GameConsoleEffect;
use crate::fixtures::fixture_console::run_line;
use crate::save::game_saves::GameSaves;
use crate::screen::game_main_menu::GameMainMenu;
use crate::tests::fixtures::console;
use crate::view::game_camera_manager::GameCameraManager;

/// What a filled menu shows: its buttons' labels, top first, and the line its Start or New game sends.
#[derive(Debug, PartialEq)]
struct Filled {
  labels: Vec<String>,
  start: String,
}

/// Fills `menu` over a game when `is_over_game`, else over none, and returns what it shows.
fn fill(menu: &mut GameMainMenu, is_over_game: bool) -> Filled {
  menu.fill(
    is_over_game,
    &GameSaves::new(None),
    &OverlayImages::new(&egui::Context::default()),
  );

  let items: &[UiMainMenuItem] = menu.lend().0.get_items();

  Filled {
    labels: items.iter().map(|item| item.label.clone()).collect(),
    start: items
      .iter()
      .find_map(|item| match &item.ask {
        UiMainMenuAsk::Line(line) if line.starts_with(GameStartCommand::NAME) => Some(line.clone()),
        _ => None,
      })
      .expect("the menu starts a game"),
  }
}

/// Clicks `menu`'s difficulty button, which sends no line.
fn step_difficulty(menu: &mut GameMainMenu) {
  menu.lend().0.ask(UiMainMenuAsk::Difficulty);

  assert!(menu.take_asked(false).is_empty(), "the button sends no line");
}

#[test]
fn starts_at_the_difficulty_its_button_names_stepping_on_from_the_stalkers() {
  let mut menu: GameMainMenu = GameMainMenu::default();

  for (is_over_game, labels) in [
    (
      false,
      vec!["Start", "Difficulty: stalker", "Load last save", "Saves", "Quit"],
    ),
    (
      true,
      vec![
        "Resume",
        "New game",
        "Difficulty: stalker",
        "Load last save",
        "Saves",
        "Stop game",
        "Quit",
      ],
    ),
  ] {
    assert_eq!(
      fill(&mut menu, is_over_game),
      Filled {
        labels: labels.into_iter().map(String::from).collect(),
        start: String::from("start all stalker"),
      }
    );
  }

  for name in ["veteran", "master", "novice", "stalker"] {
    step_difficulty(&mut menu);

    let filled: Filled = fill(&mut menu, false);

    assert_eq!(filled.start, format!("start all {name}"));
    assert_eq!(filled.labels[1], format!("Difficulty: {name}"));
  }
}

/// The line the menu's Start sends starts a new game at the difficulty its button named.
#[test]
fn runs_its_start_through_the_console_at_the_difficulty_named() {
  let mut menu: GameMainMenu = GameMainMenu::default();
  let mut console: GameConsole = console();
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());

  for difficulty in [Difficulty::Stalker, Difficulty::Veteran, Difficulty::Master] {
    let start: String = fill(&mut menu, false).start;
    let ConsoleReply::Now(answer) = run_line(&mut console, None, &camera_manager, &start) else {
      panic!("'{start}' answers at once");
    };

    assert!(!answer.is_failed, "{start}: {answer:?}");
    assert!(
      matches!(
        console.take_effects().as_slice(),
        [GameConsoleEffect::Start {
          game: GameLoadSource::New { rules, .. },
          ..
        }] if *rules == GameRules { difficulty }
      ),
      "{start}"
    );

    step_difficulty(&mut menu);
  }
}
