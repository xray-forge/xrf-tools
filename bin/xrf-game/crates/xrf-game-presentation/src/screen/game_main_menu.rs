use xrf_game_command::{CommandDeclaration, CommandNoArguments, CommandRefusal};
use xrf_game_contract::Difficulty;
use xrf_game_definition::DefinitionChoice;
use xrf_game_overlay::OverlayImages;
use xrf_game_server::{
  GameLoadArguments, GameLoadCommand, GameQuitCommand, GameServerSaves, GameStartArguments, GameStartCommand,
  GameStopCommand,
};
use xrf_game_ui::{UiMainMenu, UiMainMenuAsk, UiMainMenuItem, UiSaves};

use crate::console::commands::menu::game_menu_command::{GameMenuArguments, GameMenuCommand};
use crate::screen::game_saves_window::GameSavesWindow;

/// Game side of the main menu: its buttons, the saves window opened in their place, and the difficulty of a new game.
///
/// Without a game it has Start, the difficulty, Load last save, Saves and Quit. Over a game it has Resume, New game,
/// the difficulty, Load last save, Saves, Stop game and Quit. The difficulty button shows the one chosen,
/// and a click selects the next. At first none is, which leaves it to the tree's definition of the new game.
#[derive(Debug, Default)]
pub(crate) struct GameMainMenu {
  main_menu: UiMainMenu,
  saves: Option<GameSavesWindow>,
  /// Difficulty chosen for a new game; `None` for that of its definition.
  difficulty: Option<Difficulty>,
}

impl GameMainMenu {
  /// Name of the difficulty when none is chosen.
  const DEFAULT_DIFFICULTY: &'static str = "default";

  /// Fills the menu for whether a game runs (`is_over_game`), and the saves window from `saves` when open.
  ///
  /// `images` leases the thumbnails.
  pub(crate) fn fill(&mut self, is_over_game: bool, saves: Option<&GameServerSaves>, images: &OverlayImages) {
    let items: Vec<UiMainMenuItem> = Self::create_items(is_over_game, self.difficulty);

    if self.main_menu.get_items() != items.as_slice() || self.main_menu.is_over_game() != is_over_game {
      self.main_menu.set_items(items, is_over_game);
    }

    if let Some(window) = &mut self.saves {
      window.fill(saves, is_over_game, images);
    }
  }

  /// Closes the saves window, so the menu opens on its buttons again.
  pub(crate) fn close_saves(&mut self) {
    self.saves = None;
  }

  /// Returns the menu for the overlay build, with the saves window when it replaces the buttons.
  pub(crate) fn lend(&mut self) -> (&mut UiMainMenu, Option<&mut UiSaves>) {
    (&mut self.main_menu, self.saves.as_mut().map(GameSavesWindow::lend))
  }

  /// Takes the clicks since the last call as console lines, in order.
  ///
  /// It also opens or closes the saves window and changes the difficulty. `is_over_game` must be as at the last fill.
  pub(crate) fn take_asked(&mut self, is_over_game: bool) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();

    for ask in self.main_menu.take_asked() {
      match ask {
        UiMainMenuAsk::Line(line) => lines.push(line),
        UiMainMenuAsk::Saves => self.saves = Some(GameSavesWindow::default()),
        UiMainMenuAsk::Difficulty => {
          self.difficulty = match self.difficulty {
            None => Difficulty::ALL.first().copied(),
            Some(difficulty) => difficulty.get_harder(),
          };
        }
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

  /// Creates the buttons of the menu, over a game when `is_over_game`, each with a console line every run accepts.
  ///
  /// Start or New game starts the default new game of the tree's definitions, at `difficulty` when one is chosen.
  pub(crate) fn create_items(is_over_game: bool, difficulty: Option<Difficulty>) -> Vec<UiMainMenuItem> {
    let start: Result<String, CommandRefusal> = GameStartCommand::create_release_line(&GameStartArguments {
      difficulty,
      ..GameStartArguments::default()
    });
    let difficulty: UiMainMenuItem = UiMainMenuItem::difficulty(format!(
      "Difficulty: {}",
      difficulty.map_or(Self::DEFAULT_DIFFICULTY, |difficulty| difficulty.get_name())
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

  /// Creates the button `label` that runs `line`.
  ///
  /// A refused line is logged and returns `None`; only a wrong command declaration causes one.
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
