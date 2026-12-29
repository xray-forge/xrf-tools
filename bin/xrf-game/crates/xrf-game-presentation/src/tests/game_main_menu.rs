//! Main menu: Start and New game use the difficulty its button names, and leave it to the definitions until one is
//! chosen.

use std::sync::Arc;

use xrf_game_command::CommandDeclaration;
use xrf_game_console::ConsoleReply;
use xrf_game_contract::Difficulty;
use xrf_game_overlay::OverlayImages;
use xrf_game_server::{GameServerEffect, GameStartCommand};
use xrf_game_ui::{UiMainMenuAsk, UiMainMenuItem};

use crate::console::game_console::GameConsole;
use crate::fixtures::fixture_console::run_line;
use crate::screen::game_main_menu::GameMainMenu;
use crate::tests::fixtures::console;
use crate::view::game_camera_manager::GameCameraManager;

#[derive(Debug, PartialEq)]
struct Filled {
  labels: Vec<String>,
  start: String,
}

fn fill(menu: &mut GameMainMenu, is_over_game: bool) -> Filled {
  menu.fill(is_over_game, None, &OverlayImages::new(&egui::Context::default()));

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

fn step_difficulty(menu: &mut GameMainMenu) {
  menu.lend().0.ask(UiMainMenuAsk::Difficulty);

  assert!(menu.take_asked(false).is_empty(), "the button sends no line");
}

#[test]
fn leaves_the_difficulty_to_the_definitions_until_its_button_steps_to_one() {
  let mut menu: GameMainMenu = GameMainMenu::default();

  for (is_over_game, labels) in [
    (
      false,
      vec!["Start", "Difficulty: default", "Load last save", "Saves", "Quit"],
    ),
    (
      true,
      vec![
        "Resume",
        "New game",
        "Difficulty: default",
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
        start: String::from("start"),
      }
    );
  }

  for name in ["novice", "stalker", "veteran", "master"] {
    step_difficulty(&mut menu);

    let filled: Filled = fill(&mut menu, false);

    assert_eq!(filled.start, format!("start difficulty={name}"));
    assert_eq!(filled.labels[1], format!("Difficulty: {name}"));
  }

  step_difficulty(&mut menu);

  assert_eq!(fill(&mut menu, false).start, "start", "past the hardest none is chosen");
}

#[test]
fn runs_its_start_through_the_console_at_the_difficulty_named() {
  let mut menu: GameMainMenu = GameMainMenu::default();
  let mut console: GameConsole = console();
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());

  for difficulty in [None, Some(Difficulty::Novice), Some(Difficulty::Stalker)] {
    let start: String = fill(&mut menu, false).start;
    let ConsoleReply::Now(answer) = run_line(&mut console, None, &camera_manager, &start) else {
      panic!("'{start}' answers at once");
    };

    assert!(!answer.is_failed, "{start}: {answer:?}");
    assert!(
      matches!(
        console.take_server_effects().as_slice(),
        [GameServerEffect::Start { options }] if options.difficulty == difficulty && options.spawn.is_none()
      ),
      "{start}"
    );

    step_difficulty(&mut menu);
  }
}
