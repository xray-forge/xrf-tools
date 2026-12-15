use xrf_game_command::{CommandDeclaration, CommandNoArguments, CommandRefusal};
use xrf_game_contract::Difficulty;
use xrf_game_overlay::OverlayImages;
use xrf_game_ui::{UiMainMenu, UiMainMenuAsk, UiMainMenuItem, UiSaves};

use crate::console::commands::play::game_menu_command::{GameMenuArguments, GameMenuCommand};
use crate::console::commands::play::game_quit_command::GameQuitCommand;
use crate::console::commands::play::game_start_command::{GameStartArguments, GameStartCommand};
use crate::console::commands::play::game_stop_command::GameStopCommand;
use crate::console::commands::rules::game_rules_difficulty_command::GameRulesDifficultyCommand;
use crate::console::commands::save::game_load_command::{GameLoadArguments, GameLoadCommand};
use crate::save::game_saves::GameSaves;
use crate::screen::game_saves_window::GameSavesWindow;

/// Game side of the main menu: fills its buttons for the flow, handing them over only when changed, keeps the saves
/// window its Saves button opens in place of the buttons and the difficulty its Start or New game starts at, and
/// returns clicks as console lines. With no game: Start, the difficulty, Load last save, Saves and Quit. Over a game:
/// Resume, New game, the difficulty, Load last save, Saves, Stop game and Quit. The difficulty's button names the one
/// chosen, the stalker's until clicked, and steps on to the next.
#[derive(Debug, Default)]
pub(crate) struct GameMainMenu {
  main_menu: UiMainMenu,
  saves: Option<GameSavesWindow>,
  difficulty: Difficulty,
}

impl GameMainMenu {
  /// Fills the menu over a game when `is_over_game`, else over none, and the saves window when open over `saves`, its
  /// thumbnails leased from `images`.
  pub(crate) fn fill(&mut self, is_over_game: bool, saves: &GameSaves, images: &OverlayImages) {
    let items: Vec<UiMainMenuItem> = Self::create_items(is_over_game, self.difficulty);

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
  /// closing the saves window and stepping the difficulty on as asked; `is_over_game` as the menu was filled.
  pub(crate) fn take_asked(&mut self, is_over_game: bool) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();

    for ask in self.main_menu.take_asked() {
      match ask {
        UiMainMenuAsk::Line(line) => lines.push(line),
        UiMainMenuAsk::Saves => self.saves = Some(GameSavesWindow::default()),
        UiMainMenuAsk::Difficulty => self.difficulty = self.difficulty.get_next(),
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

  /// Creates the buttons over a game when `is_over_game`, else over none, each running the built line of a command
  /// every run holds (`create_release_line`), Start or New game starting at `difficulty`.
  pub(crate) fn create_items(is_over_game: bool, difficulty: Difficulty) -> Vec<UiMainMenuItem> {
    let start: Result<String, CommandRefusal> = GameStartCommand::create_release_line(&GameStartArguments {
      spawn: String::from(GameStartCommand::MENU_SPAWN),
      seed: None,
      difficulty: Some(difficulty),
    });
    let difficulty: UiMainMenuItem = UiMainMenuItem::difficulty(format!(
      "Difficulty: {}",
      GameRulesDifficultyCommand::name_value(difficulty)
    ));
    let load: Result<String, CommandRefusal> = GameLoadCommand::create_release_line(&GameLoadArguments { name: None });
    let quit: Result<String, CommandRefusal> = GameQuitCommand::create_release_line(&CommandNoArguments {});
    let items: Vec<Option<UiMainMenuItem>> = if is_over_game {
      vec![
        Self::create_item(
          "Resume",
          GameMenuCommand::create_release_line(&GameMenuArguments { switch: Some(false) }),
        ),
        Self::create_item("New game", start),
        Some(difficulty),
        Self::create_item("Load last save", load),
        Some(UiMainMenuItem::saves("Saves")),
        Self::create_item(
          "Stop game",
          GameStopCommand::create_release_line(&CommandNoArguments {}),
        ),
        Self::create_item("Quit", quit),
      ]
    } else {
      vec![
        Self::create_item("Start", start),
        Some(difficulty),
        Self::create_item("Load last save", load),
        Some(UiMainMenuItem::saves("Saves")),
        Self::create_item("Quit", quit),
      ]
    };

    items.into_iter().flatten().collect()
  }

  /// Creates the button labelled `label` running `line`; none where its line is refused, which only a declaration
  /// past its own bounds makes, logged as the error it is.
  fn create_item(label: &str, line: Result<String, CommandRefusal>) -> Option<UiMainMenuItem> {
    match line {
      Ok(line) => Some(UiMainMenuItem::new(label, line)),
      Err(refusal) => {
        log::error!("The main menu's {label} line is refused: {refusal}");

        None
      }
    }
  }
}
