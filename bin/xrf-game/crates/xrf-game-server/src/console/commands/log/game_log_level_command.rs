use log::LevelFilter;
use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_logging::{LogLevelChange, LogLevels};

use crate::console::commands::log::game_log_commands::GameLogCommands;
use crate::console::commands::log::game_log_level::GameLogLevel;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `log level`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameLogLevelArguments {
  /// Start of a module path, such as xrf_world, whose level is shown or set; every target by default
  #[argument(most = GameLogLevelCommand::LONGEST_TARGET)]
  pub(crate) target: Option<String>,
  /// Level to set, or default to restore the startup rule; shows the target's level by default
  #[argument(choice, usage = "[error|warn|info|debug|trace|off|default]")]
  pub(crate) level: Option<GameLogLevel>,
}

/// `log level [target] [level]`: shows the log's level, or sets it for every target or a target prefix at run time.
pub(crate) struct GameLogLevelCommand;

impl GameLogLevelCommand {
  /// Maximum target name length.
  pub(crate) const LONGEST_TARGET: usize = 128;

  /// Moves a lone target that names a level into the level, so `log level debug` sets every target.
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

  /// Sets the level of `target`, or of every target; `None` restores the startup rule.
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

  /// Checks that `word` holds only the characters of a module path.
  fn check_target(word: &str) -> Result<&str, String> {
    let is_named: bool = word
      .chars()
      .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | ':' | '-'));

    if is_named {
      Ok(word)
    } else {
      Err(format!(
        "'{word}' is no target: give a module path's start, as xrf_world or xrf_game_presentation::console"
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
  const ABOUT: &'static str = "shows or sets the log level, which starts from RUST_LOG. A level alone applies to \
    every target; with a target prefix, only to that target. The level default restores the startup rule. It controls \
    what the log file and the drawer receive, while the drawer's own filter (Control and L) only hides records";

  type Availability = Development;
  type Arguments = GameLogLevelArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameLogLevelCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameLogLevelArguments) -> ConsoleReply {
    let levels: &LogLevels = line.log_levels;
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
