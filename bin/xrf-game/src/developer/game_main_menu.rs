use xrf_game_developer::{DeveloperMainMenu, DeveloperMainMenuItem};

use crate::console::commands::game_play_commands::GamePlayCommands;
use crate::console::game_console_switch::GameConsoleSwitch;

/// Game side of the main menu: fills its buttons for the flow, handing them over only when changed, and returns clicks
/// as console lines. With no game: Start and Quit. Over a game: Resume, New game, Stop game and Quit.
#[derive(Debug, Default)]
pub(crate) struct GameMainMenu {
  main_menu: DeveloperMainMenu,
}

impl GameMainMenu {
  /// Fills the menu over a game when `is_over_game`, else over none.
  pub(crate) fn fill(&mut self, is_over_game: bool) {
    let items: Vec<DeveloperMainMenuItem> = Self::create_items(is_over_game);

    if self.main_menu.get_items() != items.as_slice() || self.main_menu.is_over_game() != is_over_game {
      self.main_menu.set_items(items, is_over_game);
    }
  }

  /// Lends the menu to the layer build.
  pub(crate) fn lend_main_menu(&mut self) -> &mut DeveloperMainMenu {
    &mut self.main_menu
  }

  /// Takes the console lines of buttons clicked since the last take, in order.
  pub(crate) fn take_asked(&mut self) -> Vec<String> {
    self.main_menu.take_asked()
  }

  /// Creates the buttons over a game when `is_over_game`, else over none.
  pub(crate) fn create_items(is_over_game: bool) -> Vec<DeveloperMainMenuItem> {
    let start: String = GamePlayCommands::create_start_line(GamePlayCommands::MENU_SPAWN);
    let quit: DeveloperMainMenuItem = DeveloperMainMenuItem::new("Quit", GamePlayCommands::QUIT);

    if is_over_game {
      vec![
        DeveloperMainMenuItem::new(
          "Resume",
          GamePlayCommands::create_menu_line(Some(GameConsoleSwitch::Off)),
        ),
        DeveloperMainMenuItem::new("New game", start),
        DeveloperMainMenuItem::new("Stop game", GamePlayCommands::STOP),
        quit,
      ]
    } else {
      vec![DeveloperMainMenuItem::new("Start", start), quit]
    }
  }
}
