use std::str::SplitWhitespace;

use xrf_game_console::{ConsoleAnswer, ConsoleArgument, ConsoleCommand, ConsoleRegistry, ConsoleReply, ConsoleValue};
use xrf_game_devtools::DevtoolsPanelKind;
use xrf_game_objects::ObjectId;

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::console::game_console_switch::GameConsoleSwitch;
use crate::read::inspect::game_inspect_read::GameInspectRead;
use crate::read::inspect::game_inspect_target::GameInspectTarget;
use crate::tools::devtools::game_panels::GamePanels;

/// Console commands for developer panels, tools mode and the inspected object, run on the open panels the game is
/// assembled with (`GamePanels`). `panel` and `tools` belong to presentation and work without a game and during
/// replays; `inspect` reads the running game.
pub(crate) struct GamePanelCommands;

impl GamePanelCommands {
  /// Panel command.
  pub(crate) const PANEL: &'static str = "panel";

  /// Inspector command.
  pub(crate) const INSPECT: &'static str = "inspect";

  /// Tools mode command.
  pub(crate) const TOOLS: &'static str = "tools";

  /// Creates the line that opens or shuts panel `kind`.
  pub(crate) fn create_line(kind: DevtoolsPanelKind, is_open: bool) -> String {
    format!(
      "{} {} {}",
      Self::PANEL,
      kind.get_name(),
      GameConsoleSwitch::of(is_open).get_word()
    )
  }

  /// Creates the line that turns tools mode on or off.
  pub(crate) fn create_tools_line(is_tools: bool) -> String {
    format!("{} {}", Self::TOOLS, GameConsoleSwitch::of(is_tools).get_word())
  }

  /// Creates the line that inspects object `id`.
  pub(crate) fn create_inspect_line(id: ObjectId) -> String {
    format!("{} {id}", Self::INSPECT)
  }

  /// Sets tools mode as `line` says, or switches it, answering the current state.
  fn run_tools(panels: &mut GamePanels, line: &str) -> ConsoleAnswer {
    let is_tools: bool = match GameConsoleSwitch::read(line) {
      Ok(Some(switch)) => switch.is_on(),
      Ok(None) => !panels.is_tools(),
      Err(refusal) => return refusal,
    };

    panels.set_tools(is_tools);

    ConsoleAnswer::succeed(vec![Self::create_tools_line(is_tools)])
  }

  /// Registers panel commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(
      ConsoleCommand::new(
        Self::PANEL,
        "[name] [on|off]",
        "lists the developer panels; with a name opens or shuts it, on or off as given",
        |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
          state.with_extension(Self::PANEL, |panels: &mut GamePanels| {
            Self::run(panels, argument.unwrap_or_default())
          })
        },
      )
      .with_argument(ConsoleArgument::new(
        "name",
        DevtoolsPanelKind::ALL.map(|kind| ConsoleValue::new(kind.get_name(), kind.get_title())),
      ))
      .with_argument(GameConsoleSwitch::create_argument()),
    );
    registry.register(ConsoleCommand::new(
      Self::INSPECT,
      "<id>",
      "shows an object of the running game in the inspector panel, opening it, and says who it is",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::inspect(state, argument.unwrap_or_default()),
    ));
    registry.register(
      ConsoleCommand::new(
        Self::TOOLS,
        "[on|off]",
        "switches tools mode, the menu bar and the panels taking the mouse, on or off as given; F10 switches it too",
        |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
          state.with_extension(Self::TOOLS, |panels: &mut GamePanels| {
            Self::run_tools(panels, argument.unwrap_or_default())
          })
        },
      )
      .with_argument(GameConsoleSwitch::create_argument()),
    );
  }

  /// Opens the inspector on the object id in `line` and asks the running game about it. Refuses a line without an id or
  /// when no game runs, and answers that it is not built in without the panels.
  fn inspect(state: &mut GameConsoleState<'_>, line: &str) -> ConsoleReply {
    if state.extensions.get::<GamePanels>().is_none() {
      return ConsoleReply::Now(GameConsoleState::describe_not_built_in(Self::INSPECT));
    }

    let word: &str = line.trim();
    let Some(id) = word.parse::<u64>().ok().and_then(ObjectId::of_raw) else {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{word}' is no object id: give its number, as the A-Life and inspector panels write it"
      )));
    };

    if state.game.is_none() {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameConsoleState::NO_GAME));
    }

    if let Some(panels) = state.extensions.get_mut::<GamePanels>() {
      panels.inspect(id);
    }

    state.ask(GameInspectRead {
      target: GameInspectTarget::Id(id),
    })
  }

  /// Lists panels when `line` names none, else opens, shuts or switches the named one.
  pub(crate) fn run(panels: &mut GamePanels, line: &str) -> ConsoleAnswer {
    let mut words: SplitWhitespace<'_> = line.split_whitespace();
    let Some(name) = words.next() else {
      return ConsoleAnswer::succeed(Self::list(panels));
    };
    let Some(kind) = DevtoolsPanelKind::of_name(name) else {
      return ConsoleAnswer::fail(format!("No panel is named '{name}': open one of {}", Self::get_names()));
    };
    let is_open: bool = match GameConsoleSwitch::read(words.next().unwrap_or_default()) {
      Ok(Some(switch)) => switch.is_on(),
      Ok(None) => !panels.is_open(kind),
      Err(refusal) => return refusal,
    };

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
      "panel {} {}",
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
