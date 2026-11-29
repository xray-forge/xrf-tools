use std::str::SplitWhitespace;

use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};
use xrf_game_developer::DeveloperPanelKind;
use xrf_game_objects::ObjectId;

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::developer::game_panels::GamePanels;
use crate::read::inspect::game_inspect_read::GameInspectRead;
use crate::read::inspect::game_inspect_target::GameInspectTarget;

/// The console's commands for the developer layer's panels: which there are, opening or shutting one, tools mode, and
/// the object the inspector shows. Presentation, so `panel` and `tools` work whether a game runs or not and during a
/// replay; `inspect` reads the running game, a replay's too.
pub(crate) struct GamePanelCommands;

impl GamePanelCommands {
  /// Turns tools mode on or off as `line` says, or switches it for none, answering what it is now.
  fn run_tools(panels: &mut GamePanels, line: &str) -> ConsoleAnswer {
    let is_tools: bool = match line.trim().to_ascii_lowercase().as_str() {
      "" => !panels.is_tools(),
      "on" => true,
      "off" => false,
      other => return ConsoleAnswer::fail(format!("'{other}' is neither on nor off")),
    };

    panels.set_tools(is_tools);

    ConsoleAnswer::succeed(vec![format!("tools {}", if is_tools { "on" } else { "off" })])
  }

  /// Puts the panels' commands into `registry`.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      "panel",
      "[name] [on|off]",
      "lists the developer panels; with a name opens or shuts it, on or off as given",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::run(state.panels, argument.unwrap_or_default()),
    ));
    registry.register(ConsoleCommand::new(
      "inspect",
      "<id>",
      "shows an object of the running game in the inspector panel, opening it, and says who it is",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::inspect(state, argument.unwrap_or_default()),
    ));
    registry.register(ConsoleCommand::new(
      "tools",
      "[on|off]",
      "switches tools mode, the bar and the panels taking the mouse, on or off as given; F10 switches it too",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
        Self::run_tools(state.panels, argument.unwrap_or_default())
      },
    ));
  }

  /// Shows the object `line` names by its id in the inspector, opening it, and asks the running game who it is; refused
  /// for a line naming no id, and while no game runs, as there is nothing to inspect.
  fn inspect(state: &mut GameConsoleState<'_>, line: &str) -> ConsoleReply {
    let word: &str = line.trim();
    let Some(id) = word.parse::<u64>().ok().and_then(ObjectId::of_raw) else {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{word}' is no object id: give its number, as the A-Life and inspector panels write it"
      )));
    };

    if state.game.is_none() {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameConsoleState::NO_GAME));
    }

    state.panels.inspect(id);
    state.ask(GameInspectRead {
      target: GameInspectTarget::Id(id),
    })
  }

  /// Lists `panels` where `line` names none; else opens or shuts the one it names as it says, or switches it.
  pub(crate) fn run(panels: &mut GamePanels, line: &str) -> ConsoleAnswer {
    let mut words: SplitWhitespace<'_> = line.split_whitespace();
    let Some(name) = words.next() else {
      return ConsoleAnswer::succeed(Self::list(panels));
    };
    let Some(kind) = DeveloperPanelKind::of_name(name) else {
      return ConsoleAnswer::fail(format!("No panel is named '{name}': open one of {}", Self::get_names()));
    };
    let is_open: bool = match words.next().map(str::to_ascii_lowercase).as_deref() {
      None => !panels.is_open(kind),
      Some("on") => true,
      Some("off") => false,
      Some(other) => return ConsoleAnswer::fail(format!("'{other}' is neither on nor off")),
    };

    if is_open {
      panels.open(kind);
    } else {
      panels.shut(kind);
    }

    ConsoleAnswer::succeed(vec![Self::describe(panels, kind)])
  }

  /// Every panel a line, its name, title and whether it is open.
  fn list(panels: &GamePanels) -> Vec<String> {
    DeveloperPanelKind::ALL
      .into_iter()
      .map(|kind| format!("{} - {}", Self::describe(panels, kind), kind.get_title()))
      .collect()
  }

  /// `kind` as the console names it with whether it is open, as `panel graphics open`.
  fn describe(panels: &GamePanels, kind: DeveloperPanelKind) -> String {
    format!(
      "panel {} {}",
      kind.get_name(),
      if panels.is_open(kind) { "open" } else { "shut" }
    )
  }

  /// The panels' names, as a refusal lists them.
  fn get_names() -> String {
    DeveloperPanelKind::ALL
      .into_iter()
      .map(DeveloperPanelKind::get_name)
      .collect::<Vec<&str>>()
      .join(", ")
  }
}
