use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration, CommandRefusal};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::tools::devtools::game_panels::GamePanels;
use crate::tools::draw::game_draw_kind::GameDrawKind;

/// What `draw` takes: what to draw and whether, switched with none.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameDrawArguments {
  /// What to draw; every kind listed with its colours with none
  #[argument(choice)]
  pub(crate) kind: Option<GameDrawKind>,
  /// Draw it on or stop off; switched with none
  pub(crate) switch: Option<bool>,
}

/// `draw [kind] [on|off]`: lists what the view can draw of A-Life and the level, or draws one, kept with the open
/// panels the game is assembled with (`GamePanels`). It belongs to presentation: never saved, recorded or sent to the
/// loop, and works without a game, while paused and during replays. The View menu runs it as lines.
pub(crate) struct GameDrawCommand;

impl GameDrawCommand {
  /// The line drawing `kind` where `is_drawn`, else stopping it.
  ///
  /// # Errors
  ///
  /// Refuses what its declaration refuses, which no kind and switch are.
  pub(crate) fn create_switch_line(kind: GameDrawKind, is_drawn: bool) -> Result<String, CommandRefusal> {
    Self::create_line(&GameDrawArguments {
      kind: Some(kind),
      switch: Some(is_drawn),
    })
  }

  /// Lists the kinds with `arguments` naming none, else sets or switches the one named.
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

  /// Returns one line per kind: name, drawn state and colours.
  fn list(panels: &GamePanels) -> Vec<String> {
    GameDrawKind::ALL
      .into_iter()
      .map(|kind| format!("{} - {}", Self::describe(panels, kind), kind.describe()))
      .collect()
  }

  /// Describes `kind` with its drawn state as the line setting it, as `draw squads on`.
  fn describe(panels: &GamePanels, kind: GameDrawKind) -> String {
    Self::create_switch_line(kind, panels.get_drawn().contains(&kind)).unwrap_or_else(|refusal| refusal.to_string())
  }

  /// Returns the kind names for refusals.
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
  const ABOUT: &'static str = "lists what the view can draw of A-Life and the level, with its colours; with a kind \
    draws it or stops, on or off as given";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = GameDrawArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameDrawCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameDrawArguments) -> ConsoleReply {
    state.with_extension(Self::NAME, |panels: &mut GamePanels| {
      ConsoleReply::Now(Self::switch(panels, arguments))
    })
  }
}
