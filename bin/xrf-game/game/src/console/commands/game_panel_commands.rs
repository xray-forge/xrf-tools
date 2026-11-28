use std::str::SplitWhitespace;

use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry};
use xrf_game_developer::DeveloperPanelKind;

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::developer::game_panels::GamePanels;

/// The console's commands for the developer layer's panels: which there are, and opening or shutting one. Presentation
/// alone, so they work whether a game runs or not and during a replay.
pub(crate) struct GamePanelCommands;

impl GamePanelCommands {
  /// Puts the panels' commands into `registry`.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      "panel",
      "[name] [on|off]",
      "lists the developer panels; with a name opens or shuts it, on or off as given",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::run(state.panels, argument.unwrap_or_default()),
    ));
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
