use std::str::SplitWhitespace;

use xrf_game_console::{ConsoleAnswer, ConsoleArgument, ConsoleCommand, ConsoleRegistry, ConsoleValue};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::console::game_console_switch::GameConsoleSwitch;
use crate::tools::devtools::game_panels::GamePanels;
use crate::tools::draw::game_debug_view::GameDebugView;
use crate::tools::draw::game_draw_kind::GameDrawKind;

/// Console commands for tool drawings and debug views, kept with the open panels the game is assembled with
/// (`GamePanels`). They belong to presentation, are never saved, recorded or sent to the loop, and work without a game,
/// while paused and during replays. The View menu runs them as lines.
pub(crate) struct GameDrawCommands;

impl GameDrawCommands {
  /// Registers drawing commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(
      ConsoleCommand::new(
        Self::DRAW,
        "[kind] [on|off]",
        "lists what the view can draw of A-Life and the level, with its colours; with a kind draws it or stops, on or \
         off as given",
        |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
          state.with_extension(Self::DRAW, |panels: &mut GamePanels| {
            Self::run(panels, argument.unwrap_or_default())
          })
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
          state.with_extension(Self::DEBUG_VIEW, |panels: &mut GamePanels| {
            Self::run_debug_view(panels, argument.unwrap_or_default())
          })
        },
      )
      .with_argument(ConsoleArgument::new(
        "view",
        GameDebugView::ALL.map(|view| ConsoleValue::new(view.get_name(), view.get_title())),
      )),
    );
  }

  /// Drawing command.
  pub(crate) const DRAW: &'static str = "draw";

  /// Debug view command.
  pub(crate) const DEBUG_VIEW: &'static str = "debug_view";

  /// Creates the line that switches drawing of `kind` to `is_drawn`.
  pub(crate) fn create_line(kind: GameDrawKind, is_drawn: bool) -> String {
    format!(
      "{} {} {}",
      Self::DRAW,
      kind.get_name(),
      GameConsoleSwitch::of(is_drawn).get_word()
    )
  }

  /// Creates the line that shows `view`; the normal picture is `debug_view off`.
  pub(crate) fn create_debug_view_line(view: GameDebugView) -> String {
    format!("{} {}", Self::DEBUG_VIEW, view.get_name())
  }

  /// Lists kinds when `line` names none, else sets or switches the named kind. Refuses unknown kinds and states other
  /// than on or off.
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

  /// Lists views when `line` names none, marking the shown one, else shows the named view. Refuses unknown names and
  /// extra words.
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

  /// Returns one line per kind: name, drawn state and colours.
  fn list(panels: &GamePanels) -> Vec<String> {
    GameDrawKind::ALL
      .into_iter()
      .map(|kind| format!("{} - {}", Self::describe(panels, kind), kind.describe()))
      .collect()
  }

  /// Returns one line per view: name, `(shown)` mark and colours.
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

  /// Describes `kind` with its drawn state, as `draw squads on`.
  fn describe(panels: &GamePanels, kind: GameDrawKind) -> String {
    Self::create_line(kind, panels.get_drawn().contains(&kind))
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
