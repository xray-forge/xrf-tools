use std::str::SplitWhitespace;

use xrf_game_console::{ConsoleAnswer, ConsoleArgument, ConsoleCommand, ConsoleRegistry, ConsoleReply, ConsoleValue};
use xrf_game_developer::DeveloperPanelKind;
use xrf_game_objects::ObjectId;

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::console::game_console_switch::GameConsoleSwitch;
use crate::developer::game_panels::GamePanels;
use crate::read::inspect::game_inspect_read::GameInspectRead;
use crate::read::inspect::game_inspect_target::GameInspectTarget;

/// The console's commands for the developer layer's panels: which there are, opening or shutting one, tools mode, and
/// the object the inspector shows. Presentation, so `panel` and `tools` work whether a game runs or not and during a
/// replay; `inspect` reads the running game, a replay's too.
pub(crate) struct GamePanelCommands;

impl GamePanelCommands {
  /// The panels' command.
  pub(crate) const PANEL: &'static str = "panel";

  /// The inspector's command.
  pub(crate) const INSPECT: &'static str = "inspect";

  /// Tools mode's command.
  pub(crate) const TOOLS: &'static str = "tools";

  /// The line that opens the panel `kind` where `is_open`, and shuts it otherwise.
  pub(crate) fn create_line(kind: DeveloperPanelKind, is_open: bool) -> String {
    format!(
      "{} {} {}",
      Self::PANEL,
      kind.get_name(),
      GameConsoleSwitch::of(is_open).get_word()
    )
  }

  /// The line that turns tools mode on where `is_tools`, and off otherwise.
  pub(crate) fn create_tools_line(is_tools: bool) -> String {
    format!("{} {}", Self::TOOLS, GameConsoleSwitch::of(is_tools).get_word())
  }

  /// The line that shows the object `id` in the inspector.
  pub(crate) fn create_inspect_line(id: ObjectId) -> String {
    format!("{} {id}", Self::INSPECT)
  }

  /// Turns tools mode on or off as `line` says, or switches it for none, answering what it is now.
  fn run_tools(panels: &mut GamePanels, line: &str) -> ConsoleAnswer {
    let is_tools: bool = match GameConsoleSwitch::read(line) {
      Ok(Some(switch)) => switch.is_on(),
      Ok(None) => !panels.is_tools(),
      Err(refusal) => return refusal,
    };

    panels.set_tools(is_tools);

    ConsoleAnswer::succeed(vec![Self::create_tools_line(is_tools)])
  }

  /// Puts the panels' commands into `registry`.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(
      ConsoleCommand::new(
        Self::PANEL,
        "[name] [on|off]",
        "lists the developer panels; with a name opens or shuts it, on or off as given",
        |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
          Self::run(state.panels, argument.unwrap_or_default())
        },
      )
      .with_argument(ConsoleArgument::new(
        "name",
        DeveloperPanelKind::ALL.map(|kind| ConsoleValue::new(kind.get_name(), kind.get_title())),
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
        "switches tools mode, the bar and the panels taking the mouse, on or off as given; F10 switches it too",
        |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
          Self::run_tools(state.panels, argument.unwrap_or_default())
        },
      )
      .with_argument(GameConsoleSwitch::create_argument()),
    );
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
