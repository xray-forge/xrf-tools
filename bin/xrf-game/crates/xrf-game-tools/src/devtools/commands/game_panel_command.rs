use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArgumentError, CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_devtools::DevtoolsPanelKind;

use crate::console::game_tools_family::GameToolsFamily;
use crate::console::game_tools_line::GameToolsLine;
use crate::devtools::game_panels::GamePanels;

/// Arguments of `panel`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GamePanelArguments {
  /// Name of the panel; every panel is listed by default
  #[argument(choice)]
  pub(crate) name: Option<DevtoolsPanelKind>,
  /// Whether the panel is open; switches by default
  pub(crate) switch: Option<bool>,
}

/// `panel [name] [on|off]`: lists the developer panels, or opens or shuts one.
///
/// It changes only the tools' `GamePanels`, so it works without a game and during replays.
pub(crate) struct GamePanelCommand;

impl GamePanelCommand {
  /// Creates the line that opens panel `kind` when `is_open`, else shuts it.
  ///
  /// # Errors
  ///
  /// Refuses arguments outside the declaration, which no panel kind and switch are.
  pub(crate) fn create_switch_line(kind: DevtoolsPanelKind, is_open: bool) -> Result<String, CommandArgumentError> {
    Self::create_line(&GamePanelArguments {
      name: Some(kind),
      switch: Some(is_open),
    })
  }

  /// Opens, shuts or switches the panel `arguments` name, or lists the panels when they name none.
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

  /// Lists the panels, one line each: name, title and open state.
  fn list(panels: &GamePanels) -> Vec<String> {
    DevtoolsPanelKind::ALL
      .into_iter()
      .map(|kind| format!("{} - {}", Self::describe(panels, kind), kind.get_title()))
      .collect()
  }

  /// Formats `kind` with its open state, such as `panel graphics open`.
  fn describe(panels: &GamePanels, kind: DevtoolsPanelKind) -> String {
    format!(
      "{} {} {}",
      Self::NAME,
      kind.get_name(),
      if panels.is_open(kind) { "open" } else { "shut" }
    )
  }

  /// Returns the panel names, for refusals.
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
  const ABOUT: &'static str = "lists the developer panels. With a name, opens or closes that panel; switches by \
    default";

  type Availability = Development;
  type Arguments = GamePanelArguments;
}

impl ConsoleDeclaration<GameToolsFamily> for GamePanelCommand {
  fn run(line: &mut GameToolsLine<'_>, arguments: GamePanelArguments) -> ConsoleReply {
    ConsoleReply::Now(Self::switch(line.panels, arguments))
  }
}
