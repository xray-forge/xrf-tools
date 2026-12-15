use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration, CommandRefusal};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_devtools::DevtoolsPanelKind;

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::tools::devtools::game_panels::GamePanels;

/// What `panel` takes: the panel to open or shut, and which, switched with none.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GamePanelArguments {
  /// The panel; every panel listed with none
  #[argument(choice)]
  pub(crate) name: Option<DevtoolsPanelKind>,
  /// Open the panel on or shut it off; switched with none
  pub(crate) switch: Option<bool>,
}

/// `panel [name] [on|off]`: lists the developer panels, or opens or shuts one, on the open panels the game is assembled
/// with (`GamePanels`). It belongs to presentation, so it works without a game and during replays; the Panels menu
/// runs it as lines.
pub(crate) struct GamePanelCommand;

impl GamePanelCommand {
  /// The line opening panel `kind` where `is_open`, else shutting it.
  ///
  /// # Errors
  ///
  /// Refuses what its declaration refuses, which no panel and switch are.
  pub(crate) fn create_switch_line(kind: DevtoolsPanelKind, is_open: bool) -> Result<String, CommandRefusal> {
    Self::create_line(&GamePanelArguments {
      name: Some(kind),
      switch: Some(is_open),
    })
  }

  /// Lists the panels with `arguments` naming none, else opens, shuts or switches the one named.
  fn switch(panels: &mut GamePanels, arguments: GamePanelArguments) -> ConsoleAnswer {
    let Some(kind) = arguments.name else {
      return match arguments.switch {
        None => ConsoleAnswer::succeed(Self::list(panels)),
        Some(_) => ConsoleAnswer::fail(format!("Name the panel to open or shut: one of {}", Self::get_names())),
      };
    };
    let is_open: bool = arguments.switch.unwrap_or_else(|| !panels.is_open(kind));

    if is_open {
      panels.open(kind);
    } else {
      panels.shut(kind);
    }

    ConsoleAnswer::succeed(vec![Self::describe(panels, kind)])
  }

  /// Returns one line per panel: name, title and open state.
  fn list(panels: &GamePanels) -> Vec<String> {
    DevtoolsPanelKind::ALL
      .into_iter()
      .map(|kind| format!("{} - {}", Self::describe(panels, kind), kind.get_title()))
      .collect()
  }

  /// Describes `kind` with its open state, as `panel graphics open`.
  fn describe(panels: &GamePanels, kind: DevtoolsPanelKind) -> String {
    format!(
      "{} {} {}",
      Self::NAME,
      kind.get_name(),
      if panels.is_open(kind) { "open" } else { "shut" }
    )
  }

  /// Returns the panel names for refusals.
  fn get_names() -> String {
    DevtoolsPanelKind::ALL
      .into_iter()
      .map(DevtoolsPanelKind::get_name)
      .collect::<Vec<&str>>()
      .join(", ")
  }
}

impl CommandDeclaration for GamePanelCommand {
  const NAME: &'static str = "panel";
  const ABOUT: &'static str = "lists the developer panels; with a name opens or shuts it, on or off as given";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = GamePanelArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GamePanelCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GamePanelArguments) -> ConsoleReply {
    state.with_extension(Self::NAME, |panels: &mut GamePanels| {
      ConsoleReply::Now(Self::switch(panels, arguments))
    })
  }
}
