use xrf_game_overlay::OverlayImages;
use xrf_game_ui::{UiMainMenu, UiMainMenuAsk, UiMainMenuItem, UiSaves};

use crate::console::commands::game_play_commands::GamePlayCommands;
use crate::console::commands::game_save_commands::GameSaveCommands;
use crate::console::game_console_switch::GameConsoleSwitch;
use crate::save::game_saves::GameSaves;
use crate::screen::game_saves_window::GameSavesWindow;

/// Game side of the main menu: fills its buttons for the flow, handing them over only when changed, keeps the saves
/// window its Saves button opens in place of the buttons, and returns clicks as console lines. With no game: Start,
/// Load last save, Saves and Quit. Over a game: Resume, New game, Load last save, Saves, Stop game and Quit.
#[derive(Debug, Default)]
pub(crate) struct GameMainMenu {
  main_menu: UiMainMenu,
  saves: Option<GameSavesWindow>,
}

impl GameMainMenu {
  /// Fills the menu over a game when `is_over_game`, else over none, and the saves window when open over `saves`, its
  /// thumbnails leased from `images`.
  pub(crate) fn fill(&mut self, is_over_game: bool, saves: &GameSaves, images: &OverlayImages) {
    let items: Vec<UiMainMenuItem> = Self::create_items(is_over_game);

    if self.main_menu.get_items() != items.as_slice() || self.main_menu.is_over_game() != is_over_game {
      self.main_menu.set_items(items, is_over_game);
    }

    if let Some(window) = &mut self.saves {
      window.fill(saves, is_over_game, images);
    }
  }

  /// Closes the saves window, as the menu hides, so it opens on its buttons again.
  pub(crate) fn close_saves(&mut self) {
    self.saves = None;
  }

  /// Lends the menu to the layer build, with the saves window when it shows in place of the buttons.
  pub(crate) fn lend(&mut self) -> (&mut UiMainMenu, Option<&mut UiSaves>) {
    (&mut self.main_menu, self.saves.as_mut().map(GameSavesWindow::lend))
  }

  /// Takes what the buttons and the saves window asked since the last take as console lines, in order, opening or
  /// closing the saves window as asked; `is_over_game` as the menu was filled.
  pub(crate) fn take_asked(&mut self, is_over_game: bool) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();

    for ask in self.main_menu.take_asked() {
      match ask {
        UiMainMenuAsk::Line(line) => lines.push(line),
        UiMainMenuAsk::Saves => self.saves = Some(GameSavesWindow::default()),
      }
    }

    if let Some(window) = &mut self.saves {
      let (asked, is_closed): (Vec<String>, bool) = window.take_asked(is_over_game);

      lines.extend(asked);

      if is_closed {
        self.saves = None;
      }
    }

    lines
  }

  /// Creates the buttons over a game when `is_over_game`, else over none.
  pub(crate) fn create_items(is_over_game: bool) -> Vec<UiMainMenuItem> {
    let start: String = GamePlayCommands::create_start_line(GamePlayCommands::MENU_SPAWN);
    let quit: UiMainMenuItem = UiMainMenuItem::new("Quit", GamePlayCommands::QUIT);
    let load: UiMainMenuItem = UiMainMenuItem::new("Load last save", GameSaveCommands::LOAD);
    let saves: UiMainMenuItem = UiMainMenuItem::saves("Saves");

    if is_over_game {
      vec![
        UiMainMenuItem::new(
          "Resume",
          GamePlayCommands::create_menu_line(Some(GameConsoleSwitch::Off)),
        ),
        UiMainMenuItem::new("New game", start),
        load,
        saves,
        UiMainMenuItem::new("Stop game", GamePlayCommands::STOP),
        quit,
      ]
    } else {
      vec![UiMainMenuItem::new("Start", start), load, saves, quit]
    }
  }
}
