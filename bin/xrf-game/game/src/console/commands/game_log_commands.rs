use std::str::FromStr;
use std::sync::Arc;

use log::LevelFilter;
use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry};
use xrf_logging::{LogLevelChange, LogLevels};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// The console's commands for the log: its level, shown and set while the game runs, for every target or for the
/// targets a name starts. Presentation's alone: the loop is sent nothing and nothing is recorded.
pub(crate) struct GameLogCommands;

impl GameLogCommands {
  /// The word that takes a level set here back to the start's rule.
  const DEFAULT: &'static str = "default";

  /// How long a target's name may be: a module path is a few dozen characters.
  const LONGEST_TARGET: usize = 128;

  /// Puts the log's commands into `registry`, setting `levels`.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>, levels: Arc<LogLevels>) {
    registry.register(ConsoleCommand::new(
      "log_level",
      "[target] [error|warn|info|debug|trace|off|default]",
      "the log's level, from RUST_LOG at the start: alone shows it, a level sets every target's, a target prefix and \
       a level that target's, default takes one back. It decides what reaches the log file and the drawer; the \
       drawer's own filter (Control and L) only hides what was logged",
      move |_: &mut GameConsoleState<'_>, argument: Option<&str>| Self::run(&levels, argument),
    ));
  }

  /// Runs `log_level` with `argument` against `levels`.
  fn run(levels: &LogLevels, argument: Option<&str>) -> ConsoleAnswer {
    let words: Vec<&str> = argument.unwrap_or_default().split_whitespace().collect();

    match words.as_slice() {
      [] => Self::show(levels),
      [word] => match Self::read_level(word) {
        Some(level) => Self::set(levels, None, level),
        None => Self::read_target(word).map_or_else(ConsoleAnswer::fail, |target| {
          ConsoleAnswer::succeed(vec![format!(
            "{target} logs {}",
            Self::describe_level(levels.find_level(target))
          )])
        }),
      },
      [target, word] => {
        let Some(level) = Self::read_level(word) else {
          return ConsoleAnswer::fail(format!(
            "'{word}' is no level: give error, warn, info, debug, trace, off or default"
          ));
        };

        Self::read_target(target).map_or_else(ConsoleAnswer::fail, |target| Self::set(levels, Some(target), level))
      }
      _ => ConsoleAnswer::fail("Give at most a target and a level, as log_level xrf_world trace"),
    }
  }

  /// The rules the log started with and the levels set over them.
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

  /// Sets `target`'s level, every target's where none, to `level`; none takes it back.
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

  /// The level `word` names, `Some(None)` for `default`; none for a word that names no level.
  fn read_level(word: &str) -> Option<Option<LevelFilter>> {
    if word.eq_ignore_ascii_case(Self::DEFAULT) {
      return Some(None);
    }

    LevelFilter::from_str(word).ok().map(Some)
  }

  /// `word` as a target's name, or why it is none: a module path's characters, at most `LONGEST_TARGET` of them.
  fn read_target(word: &str) -> Result<&str, String> {
    let is_named: bool = word
      .chars()
      .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | ':' | '-'));

    match is_named && word.len() <= Self::LONGEST_TARGET {
      true => Ok(word),
      false => Err(format!(
        "'{}' is no target: give a module path's start, as xrf_world or xrf_game::console, at most {} characters",
        word.chars().take(Self::LONGEST_TARGET).collect::<String>(),
        Self::LONGEST_TARGET
      )),
    }
  }

  /// How the records at `level` and above read: `at debug and above`, or `nothing` where it is off.
  fn describe_level(level: LevelFilter) -> String {
    match level {
      LevelFilter::Off => String::from("nothing"),
      LevelFilter::Error => String::from("errors alone"),
      level => format!("at {} and above", level.as_str().to_lowercase()),
    }
  }
}
