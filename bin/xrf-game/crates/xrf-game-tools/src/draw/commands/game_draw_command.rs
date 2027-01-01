use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArgumentError, CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::game_tools_family::GameToolsFamily;
use crate::console::game_tools_line::GameToolsLine;
use crate::devtools::game_panels::GamePanels;
use crate::draw::game_draw_kind::GameDrawKind;

/// Arguments of `draw`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameDrawArguments {
  /// Kind to draw; every kind is listed with its colours by default
  #[argument(choice)]
  pub(crate) kind: Option<GameDrawKind>,
  /// Whether to draw the kind; switches by default
  pub(crate) switch: Option<bool>,
}

/// `draw [kind] [on|off]`: lists what the tools can draw of A-Life and the level, or switches one kind.
///
/// It changes only the tools' `GamePanels`: never saved, recorded or sent to the loop. It works without a game, while
/// paused and during replays.
pub(crate) struct GameDrawCommand;

impl GameDrawCommand {
  /// Creates the line that draws `kind` when `is_drawn`, else stops drawing it.
  ///
  /// # Errors
  ///
  /// Refuses arguments outside the declaration, which no kind and switch are.
  pub(crate) fn create_switch_line(kind: GameDrawKind, is_drawn: bool) -> Result<String, CommandArgumentError> {
    Self::create_line(&GameDrawArguments {
      kind: Some(kind),
      switch: Some(is_drawn),
    })
  }

  /// Sets or toggles the kind `arguments` name, or lists the kinds when they name none.
  fn switch(panels: &mut GamePanels, arguments: GameDrawArguments) -> ConsoleAnswer {
    let Some(kind) = arguments.kind else {
      return match arguments.switch {
        None => ConsoleAnswer::succeed(Self::list(panels)),
        Some(_) => ConsoleAnswer::fail(format!("Name what to draw or stop: one of {}", Self::get_names())),
      };
    };
    let is_drawn: bool = arguments.switch.unwrap_or_else(|| !panels.get_drawn().contains(&kind));

    panels.set_drawn(kind, is_drawn);

    ConsoleAnswer::succeed(vec![Self::describe(panels, kind)])
  }

  /// Lists the kinds, one line each: name, drawn state and colours.
  fn list(panels: &GamePanels) -> Vec<String> {
    GameDrawKind::ALL
      .into_iter()
      .map(|kind| format!("{} - {}", Self::describe(panels, kind), kind.describe()))
      .collect()
  }

  /// Formats `kind` with its drawn state as the line that sets it, such as `draw squads on`.
  fn describe(panels: &GamePanels, kind: GameDrawKind) -> String {
    Self::create_switch_line(kind, panels.get_drawn().contains(&kind)).unwrap_or_else(|error| error.to_string())
  }

  /// Returns the kind names, for refusals.
  fn get_names() -> String {
    GameDrawKind::ALL
      .into_iter()
      .map(GameDrawKind::get_name)
      .collect::<Vec<&str>>()
      .join(", ")
  }
}

impl CommandDeclaration for GameDrawCommand {
  const NAME: &'static str = "draw";
  const ABOUT: &'static str = "lists what the view can draw of A-Life and the level, with its colours. With a kind, \
    starts or stops drawing it; switches by default";

  type Availability = Development;
  type Arguments = GameDrawArguments;
}

impl ConsoleDeclaration<GameToolsFamily> for GameDrawCommand {
  fn run(line: &mut GameToolsLine<'_>, arguments: GameDrawArguments) -> ConsoleReply {
    ConsoleReply::Now(Self::switch(line.panels, arguments))
  }
}
