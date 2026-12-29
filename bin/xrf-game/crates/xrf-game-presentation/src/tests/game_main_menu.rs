//! Main menu: its buttons, and Start and New game, which leave everything to the tree's definitions.

use std::sync::Arc;

use xrf_game_command::CommandDeclaration;
use xrf_game_console::ConsoleReply;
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

#[test]
fn starts_the_default_new_game_from_a_menu_without_a_game_and_over_one() {
  let mut menu: GameMainMenu = GameMainMenu::default();

  for (is_over_game, labels) in [
    (false, vec!["Start", "Load last save", "Saves", "Quit"]),
    (
      true,
      vec!["Resume", "New game", "Load last save", "Saves", "Stop game", "Quit"],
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
}

#[test]
fn runs_its_start_through_the_console_choosing_nothing() {
  let mut console: GameConsole = console();
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let start: String = fill(&mut GameMainMenu::default(), false).start;
  let ConsoleReply::Now(answer) = run_line(&mut console, None, &camera_manager, &start) else {
    panic!("'{start}' answers at once");
  };

  assert!(!answer.is_failed, "{start}: {answer:?}");
  assert!(matches!(
    console.take_server_effects().as_slice(),
    [GameServerEffect::Start { options }] if options.difficulties.is_empty() && options.game.is_none()
  ));
}
