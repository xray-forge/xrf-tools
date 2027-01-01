use xrf_collections::BTreeMap;
use xrf_game_command::{CommandArgumentError, CommandDeclaration, CommandNoArguments};
use xrf_game_server::{
  GameLoadArguments, GameLoadCommand, GameQuitCommand, GameStartArguments, GameStartCommand, GameStopCommand,
};
use xrf_game_state::DifficultyChoice;
use xrf_game_ui::{UiMainMenu, UiMainMenuDifficulty, UiMainMenuItem, UiMainMenuRequest, UiSaves};

use crate::console::commands::menu::game_menu_command::{GameMenuArguments, GameMenuCommand};
use crate::screen::game_main_menu_difficulties::GameMainMenuDifficulties;
use crate::screen::game_main_menu_source::GameMainMenuSource;
use crate::screen::game_saves_window::GameSavesWindow;

/// Game side of the main menu: its buttons, its difficulties and the saves window opened in their place.
///
/// Without a game it has Start, Load last save, Saves and Quit. Over a game it has Resume, New game, Load last save,
/// Saves, Stop game and Quit. A row for each difficulty of the tree follows them once its definitions are read.
#[derive(Debug, Default)]
pub(crate) struct GameMainMenu {
  main_menu: UiMainMenu,
  difficulties: GameMainMenuDifficulties,
  saves: Option<GameSavesWindow>,
}

impl GameMainMenu {
  /// Fills the menu from `source`, and the saves window when open.
  pub(crate) fn fill(&mut self, source: &GameMainMenuSource<'_>) {
    let GameMainMenuSource {
      is_over_game,
      definitions,
      rules,
      is_replaying,
      saves,
      images,
    } = *source;

    self.difficulties.follow(rules, is_replaying);

    // Over a game the rows wait for its rules.
    let (rows, words): (Vec<UiMainMenuDifficulty>, Vec<String>) = match definitions {
      Some(definitions) if rules.is_some() == is_over_game => {
        let choices: BTreeMap<String, DifficultyChoice> = self.difficulties.list_choices(definitions);

        (
          self.difficulties.create_rows(definitions, &choices),
          GameMainMenuDifficulties::list_start_words(definitions, &choices),
        )
      }
      _ => (Vec::new(), Vec::new()),
    };
    let items: Vec<UiMainMenuItem> = Self::create_items(is_over_game, words);

    if self.main_menu.get_items() != items.as_slice() || self.main_menu.is_over_game() != is_over_game {
      self.main_menu.set_items(items, is_over_game);
    }

    if self.main_menu.get_difficulties() != rows.as_slice() {
      self.main_menu.set_difficulties(rows);
    }

    if let Some(window) = &mut self.saves {
      window.fill(saves, is_over_game, images);
    }
  }

  /// Closes the menu, which opens again on its buttons, and returns the console lines of what was picked over the game.
  ///
  /// While `is_loading`, the picks are forgotten, since another game takes the place of theirs. `is_held` tells that
  /// the game still stands still without the menu.
  pub(crate) fn close(&mut self, is_loading: bool, is_held: bool) -> Vec<String> {
    self.saves = None;

    if is_loading {
      self.difficulties.forget_awaited();
    }

    self
      .difficulties
      .send(is_held)
      .into_iter()
      .filter_map(|line| Self::accept_line("difficulty", line))
      .collect()
  }

  /// Returns the menu for the overlay build, with the saves window when it replaces the buttons.
  pub(crate) fn lend(&mut self) -> (&mut UiMainMenu, Option<&mut UiSaves>) {
    (&mut self.main_menu, self.saves.as_mut().map(GameSavesWindow::lend))
  }

  /// Takes the clicks since the last call as console lines, in order.
  ///
  /// It also opens or closes the saves window. `is_over_game` must be as at the last fill.
  pub(crate) fn take_asked(&mut self, is_over_game: bool) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();

    for request in self.main_menu.take_asked() {
      match request {
        UiMainMenuRequest::Line(line) => lines.push(line),
        UiMainMenuRequest::Saves => self.saves = Some(GameSavesWindow::default()),
        UiMainMenuRequest::Preset { difficulty, preset } => {
          let line: Option<Result<String, CommandArgumentError>> = self.difficulties.pick(difficulty, preset);

          lines.extend(line.and_then(|line| Self::accept_line("difficulty", line)));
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
  /// Start or New game starts the default new game of the tree's definitions, at the presets that `difficulties` name,
  /// each as `gameplay:veteran`.
  pub(crate) fn create_items(is_over_game: bool, difficulties: Vec<String>) -> Vec<UiMainMenuItem> {
    let start: Result<String, CommandArgumentError> = GameStartCommand::create_release_line(&GameStartArguments {
      difficulties,
      ..GameStartArguments::default()
    });
    let load: Result<String, CommandArgumentError> =
      GameLoadCommand::create_release_line(&GameLoadArguments { name: None });
    let quit: Result<String, CommandArgumentError> = GameQuitCommand::create_release_line(&CommandNoArguments {});
    let items: Vec<Option<UiMainMenuItem>> = if is_over_game {
      vec![
        Self::create_item(
          "Resume",
          GameMenuCommand::create_release_line(&GameMenuArguments { switch: Some(false) }),
        ),
        Self::create_item("New game", start),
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
        Self::create_item("Load last save", load),
        Some(UiMainMenuItem::saves("Saves")),
        Self::create_item("Quit", quit),
      ]
    };

    items.into_iter().flatten().collect()
  }

  /// Creates the button `label` that runs `line`; `None` for a refused line.
  fn create_item(label: &str, line: Result<String, CommandArgumentError>) -> Option<UiMainMenuItem> {
    Self::accept_line(label, line).map(|line| UiMainMenuItem::new(label, line))
  }

  /// Returns the `line` that `label` runs.
  ///
  /// A refused line is logged and returns `None`; only a wrong command declaration causes one.
  fn accept_line(label: &str, line: Result<String, CommandArgumentError>) -> Option<String> {
    match line {
      Ok(line) => Some(line),
      Err(error) => {
        log::error!("The main menu's {label} line is refused: {error}");

        None
      }
    }
  }
}
