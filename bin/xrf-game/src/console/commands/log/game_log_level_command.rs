use log::LevelFilter;
use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_logging::{LogLevelChange, LogLevels};

use crate::console::commands::log::game_log_commands::GameLogCommands;
use crate::console::commands::log::game_log_level::GameLogLevel;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `log level` takes: a target prefix, a level, both, or neither.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameLogLevelArguments {
  /// The start of a module path whose records it shows or sets, as xrf_world; a level alone sets every target's
  #[argument(most = GameLogLevelCommand::LONGEST_TARGET)]
  pub(crate) target: Option<String>,
  /// The level to set, default taking the startup rule back; the target's shown with none
  #[argument(choice, usage = "[error|warn|info|debug|trace|off|default]")]
  pub(crate) level: Option<GameLogLevel>,
}

/// `log level [target] [level]`, a verb of the log group: shows the log's level, from `RUST_LOG` at the start, or sets
/// it for every target or a target prefix, at run time. A lone word naming a level is the level, so a level alone sets
/// every target's.
pub(crate) struct GameLogLevelCommand;

impl GameLogLevelCommand {
  /// Maximum target name length.
  pub(crate) const LONGEST_TARGET: usize = 128;

  /// `arguments` as they are run: a lone target naming a level is that level, as a line naming a level alone reads
  /// into a target, so `log level debug` sets every target's.
  pub(crate) fn settle(arguments: GameLogLevelArguments) -> GameLogLevelArguments {
    match (
      arguments.target.as_deref().and_then(GameLogLevel::of_name),
      arguments.level,
    ) {
      (Some(level), None) => GameLogLevelArguments {
        target: None,
        level: Some(level),
      },
      _ => arguments,
    }
  }

  /// Shows the startup rules and the levels set over them.
  fn show(levels: &LogLevels) -> ConsoleAnswer {
    let changes: Vec<LogLevelChange> = levels.list_changes();
    let mut lines: Vec<String> = vec![format!("Started from {}", levels.get_rules().describe())];

    if changes.is_empty() {
      lines.push(String::from("Nothing set while running"));
    }

    lines.extend(changes.iter().map(|change| {
      format!(
        "Set while running: {} at {}",
        change.target.as_deref().unwrap_or("every target"),
        change.level.as_str().to_lowercase()
      )
    }));

    ConsoleAnswer::succeed(lines)
  }

  /// Sets the level of `target`, or every target, to `level`; `None` restores it.
  fn set(levels: &LogLevels, target: Option<&str>, level: Option<LevelFilter>) -> ConsoleAnswer {
    if let Err(error) = levels.set(target, level) {
      return ConsoleAnswer::fail(format!("The level is left as it was: {error}"));
    }

    let named: &str = target.unwrap_or("every target");
    let line: String = match level {
      Some(level) => format!("{named} logs {} from now", Self::describe_level(level)),
      None => format!("{named} is back to the start's rule"),
    };

    ConsoleAnswer::succeed(vec![line])
  }

  /// Checks `word` as a target name: module path characters.
  fn check_target(word: &str) -> Result<&str, String> {
    let is_named: bool = word
      .chars()
      .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | ':' | '-'));

    if is_named {
      Ok(word)
    } else {
      Err(format!(
        "'{word}' is no target: give a module path's start, as xrf_world or xrf_game::console"
      ))
    }
  }

  /// Describes `level` as `at debug and above`, or `nothing` when off.
  fn describe_level(level: LevelFilter) -> String {
    match level {
      LevelFilter::Off => String::from("nothing"),
      LevelFilter::Error => String::from("errors alone"),
      level => format!("at {} and above", level.as_str().to_lowercase()),
    }
  }
}

impl CommandDeclaration for GameLogLevelCommand {
  const NAME: &'static str = "level";
  const GROUP: Option<&'static str> = Some(GameLogCommands::LOG);
  const ABOUT: &'static str = "the log's level, from RUST_LOG at the start: alone shows it, a level sets every \
    target's, a target prefix and a level that target's, default takes one back. It decides what reaches the log file \
    and the drawer; the drawer's own filter (Control and L) only hides what was logged";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = GameLogLevelArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameLogLevelCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameLogLevelArguments) -> ConsoleReply {
    let levels: &LogLevels = state.log_levels;
    let arguments: GameLogLevelArguments = Self::settle(arguments);

    ConsoleReply::Now(match (arguments.target.as_deref(), arguments.level) {
      (None, None) => Self::show(levels),
      (None, Some(level)) => Self::set(levels, None, level.get_filter()),
      (Some(word), None) => Self::check_target(word).map_or_else(ConsoleAnswer::fail, |target| {
        ConsoleAnswer::succeed(vec![format!(
          "{target} logs {}",
          Self::describe_level(levels.find_level(target))
        )])
      }),
      (Some(word), Some(level)) => Self::check_target(word).map_or_else(ConsoleAnswer::fail, |target| {
        Self::set(levels, Some(target), level.get_filter())
      }),
    })
  }
}
