use std::str::SplitWhitespace;

use xrf_game_console::{ConsoleAnswer, ConsoleArgument, ConsoleCommand, ConsoleRegistry, ConsoleValue};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::console::game_console_switch::GameConsoleSwitch;
use crate::developer::game_panels::GamePanels;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;

/// The console's commands for what the developer's tools draw into the view and which picture it shows:
/// presentation's, held with the panels and never saved, so they work whether a game runs or not, while paused and
/// during a replay, and nothing of them is sent to the loop or recorded. The tools bar's View menu runs them as lines.
pub(crate) struct GameDrawCommands;

impl GameDrawCommands {
  /// Puts the drawing's commands into `registry`.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(
      ConsoleCommand::new(
        Self::DRAW,
        "[kind] [on|off]",
        "lists what the view can draw of A-Life and the level, with its colours; with a kind draws it or stops, on or \
         off as given",
        |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
          Self::run(state.panels, argument.unwrap_or_default())
        },
      )
      .with_argument(ConsoleArgument::new(
        "kind",
        GameDrawKind::ALL.map(|kind| ConsoleValue::new(kind.get_name(), kind.get_title())),
      ))
      .with_argument(GameConsoleSwitch::create_argument()),
    );
    registry.register(
      ConsoleCommand::new(
        Self::DEBUG_VIEW,
        "[view|off]",
        "lists the pictures the view can show in place of its normal one, with how their colours read; with a view \
         shows it, off going back to the normal picture",
        |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
          Self::run_debug_view(state.panels, argument.unwrap_or_default())
        },
      )
      .with_argument(ConsoleArgument::new(
        "view",
        GameDebugView::ALL.map(|view| ConsoleValue::new(view.get_name(), view.get_title())),
      )),
    );
  }

  /// The drawing's command.
  pub(crate) const DRAW: &'static str = "draw";

  /// The debug view's command.
  pub(crate) const DEBUG_VIEW: &'static str = "debug_view";

  /// The line that draws `kind` where `is_drawn`, and stops drawing it otherwise.
  pub(crate) fn create_line(kind: GameDrawKind, is_drawn: bool) -> String {
    format!(
      "{} {} {}",
      Self::DRAW,
      kind.get_name(),
      GameConsoleSwitch::of(is_drawn).get_word()
    )
  }

  /// The line that shows `view`, the normal picture's being `debug_view off`.
  pub(crate) fn create_debug_view_line(view: GameDebugView) -> String {
    format!("{} {}", Self::DEBUG_VIEW, view.get_name())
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
    let is_drawn: bool = match GameConsoleSwitch::read(words.next().unwrap_or_default()) {
      Ok(Some(switch)) => switch.is_on(),
      Ok(None) => !panels.get_drawn().contains(&kind),
      Err(refusal) => return refusal,
    };

    if let Some(extra) = words.next() {
      return ConsoleAnswer::fail(format!("'{extra}' is past what draw takes: a kind, then on or off"));
    }

    panels.set_drawn(kind, is_drawn);

    ConsoleAnswer::succeed(vec![Self::describe(panels, kind)])
  }

  /// Lists every picture where `line` names none, the one shown marked; else shows the view it names; refused for a
  /// name no view has or a word past it.
  pub(crate) fn run_debug_view(panels: &mut GamePanels, line: &str) -> ConsoleAnswer {
    let mut words: SplitWhitespace<'_> = line.split_whitespace();
    let Some(name) = words.next() else {
      return ConsoleAnswer::succeed(Self::list_debug_views(panels));
    };
    let Some(view) = GameDebugView::of_name(name) else {
      let names: Vec<&str> = GameDebugView::ALL.into_iter().map(GameDebugView::get_name).collect();

      return ConsoleAnswer::fail(format!(
        "No debug view is named '{name}': show one of {}",
        names.join(", ")
      ));
    };

    if let Some(extra) = words.next() {
      return ConsoleAnswer::fail(format!("'{extra}' is past what debug_view takes: one view, or off"));
    }

    panels.set_debug_view(view);

    ConsoleAnswer::succeed(vec![format!("Showing {}: {}", view.get_name(), view.describe())])
  }

  /// Every kind a line: its name, whether it is drawn, and what it draws in which colours.
  fn list(panels: &GamePanels) -> Vec<String> {
    GameDrawKind::ALL
      .into_iter()
      .map(|kind| format!("{} - {}", Self::describe(panels, kind), kind.describe()))
      .collect()
  }

  /// Every picture a line: its name, marked `(shown)` where shown, and what it shows in which colours.
  fn list_debug_views(panels: &GamePanels) -> Vec<String> {
    GameDebugView::ALL
      .into_iter()
      .map(|view| {
        let shown: &str = if view == panels.get_debug_view() {
          " (shown)"
        } else {
          ""
        };

        format!("{}{shown} - {}", view.get_name(), view.describe())
      })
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
