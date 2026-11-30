use std::str::SplitWhitespace;

use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::developer::game_panels::GamePanels;
use crate::draw::game_draw_kind::GameDrawKind;

/// The console's command for what the developer's tools draw into the view: presentation's, held with the panels and
/// never saved, so it works whether a game runs or not, while paused and during a replay, and nothing of it is sent to
/// the loop or recorded. The tools bar's Draw menu runs it as lines.
pub(crate) struct GameDrawCommands;

impl GameDrawCommands {
  /// Puts the drawing's command into `registry`.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      "draw",
      "[kind] [on|off]",
      "lists what the view can draw of A-Life and the level, with its colours; with a kind draws it or stops, on or \
       off as given",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::run(state.panels, argument.unwrap_or_default()),
    ));
  }

  /// The line that draws `kind` where `is_drawn`, and stops drawing it otherwise.
  pub(crate) fn create_line(kind: GameDrawKind, is_drawn: bool) -> String {
    format!("draw {} {}", kind.get_name(), if is_drawn { "on" } else { "off" })
  }

  /// Lists every kind where `line` names none; else draws the kind it names or stops, as it says, or switches it;
  /// refused for a kind not in the list or a state neither on nor off.
  pub(crate) fn run(panels: &mut GamePanels, line: &str) -> ConsoleAnswer {
    let mut words: SplitWhitespace<'_> = line.split_whitespace();
    let Some(name) = words.next() else {
      return ConsoleAnswer::succeed(Self::list(panels));
    };
    let Some(kind) = GameDrawKind::of_name(name) else {
      return ConsoleAnswer::fail(format!(
        "Nothing to draw is named '{name}': draw one of {}",
        Self::get_names()
      ));
    };
    let is_drawn: bool = match words.next().map(str::to_ascii_lowercase).as_deref() {
      None => !panels.get_drawn().contains(&kind),
      Some("on") => true,
      Some("off") => false,
      Some(other) => return ConsoleAnswer::fail(format!("'{other}' is neither on nor off")),
    };

    if let Some(extra) = words.next() {
      return ConsoleAnswer::fail(format!("'{extra}' is past what draw takes: a kind, then on or off"));
    }

    panels.set_drawn(kind, is_drawn);

    ConsoleAnswer::succeed(vec![Self::describe(panels, kind)])
  }

  /// Every kind a line: its name, whether it is drawn, and what it draws in which colours.
  fn list(panels: &GamePanels) -> Vec<String> {
    GameDrawKind::ALL
      .into_iter()
      .map(|kind| format!("{} - {}", Self::describe(panels, kind), kind.describe()))
      .collect()
  }

  /// `kind` with whether it is drawn, as `draw squads on`.
  fn describe(panels: &GamePanels, kind: GameDrawKind) -> String {
    Self::create_line(kind, panels.get_drawn().contains(&kind))
  }

  /// The kinds' names, as a refusal lists them.
  fn get_names() -> String {
    GameDrawKind::ALL
      .into_iter()
      .map(GameDrawKind::get_name)
      .collect::<Vec<&str>>()
      .join(", ")
  }
}
