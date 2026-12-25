use std::io::{self, Write};
use std::sync::Arc;

use clap::{Arg, Command, CommandFactory};
use xrf_game_command::{CommandAvailability, CommandSignature};
use xrf_game_console::ConsoleCommandInfo;
use xrf_game_presentation::GameConsole;
use xrf_game_wire::{
  GameAvailability, GameConsoleCommandDescription, GameConsoleDescription, GameDescription, GameLaunchDescription,
  GameLaunchOptionDescription, GameLaunchVerbDescription, GameReadDescription,
};
use xrf_logging::{LogFilter, LogLevels};

use crate::arguments::game_arguments::GameArguments;
use crate::launch::windowed::game_development_option::GameDevelopmentOption;
use crate::run::game_run::GameRun;

/// Describes the game's interfaces from what this build holds (`GameDescription`): the command line from its parser,
/// the console from the one the game is assembled with, every command registered with no game running, window open or
/// data loaded, and the reads from the list the control endpoint answers by. `xrf-game help` answers with it before
/// anything of a run starts, and a run the bridge drives describes its own console once at its start, for the line
/// protocol's `describe`.
pub struct GameDescriber;

impl GameDescriber {
  /// Describes this build's command line, console and reads, the console's `log level` given levels installed
  /// nowhere, which no description reads.
  pub fn describe() -> GameDescription {
    Self::describe_assembled(&GameRun::create_console(Arc::new(LogLevels::new(
      LogFilter::from_environment(),
    ))))
  }

  /// Describes this build's command line, `console`, one the game is assembled with (`GameRun::create_console`), and
  /// reads.
  pub(crate) fn describe_assembled(console: &GameConsole) -> GameDescription {
    GameDescription::new(
      Self::describe_launch(),
      Self::describe_console(console),
      GameRun::list_reads().iter().map(Self::describe_read).collect(),
    )
  }

  /// Writes the `help` verb's answer to `output`: with `is_json` the description as indented JSON, else the command
  /// line's help as `--help` writes it.
  ///
  /// # Errors
  ///
  /// Returns an error when `output` cannot be written to.
  pub fn write_help(output: &mut impl Write, is_json: bool) -> io::Result<()> {
    if is_json {
      serde_json::to_writer_pretty(&mut *output, &Self::describe())?;
      writeln!(output)
    } else {
      GameArguments::command().write_long_help(output)
    }
  }

  /// Describes the command line as its parser knows it once built: the bare command line's options, `--help` and
  /// `--version` among them, then each verb, `help` included, each in the order its help lists them.
  fn describe_launch() -> GameLaunchDescription {
    let mut command: Command = GameArguments::command();

    command.build();

    GameLaunchDescription {
      options: Self::describe_options(&command),
      verbs: command
        .get_subcommands()
        .filter(|verb| !verb.is_hide_set())
        .map(|verb| GameLaunchVerbDescription {
          name: String::from(verb.get_name()),
          about: verb
            .get_long_about()
            .or_else(|| verb.get_about())
            .map(ToString::to_string)
            .unwrap_or_default(),
          arguments: verb
            .get_positionals()
            .filter(|argument| !argument.is_hide_set())
            .map(Self::describe_option)
            .collect(),
          options: Self::describe_options(verb),
        })
        .collect(),
    }
  }

  /// Describes the options `command` takes, its positional arguments aside.
  fn describe_options(command: &Command) -> Vec<GameLaunchOptionDescription> {
    command
      .get_arguments()
      .filter(|argument| !argument.is_hide_set() && !argument.is_positional())
      .map(Self::describe_option)
      .collect()
  }

  /// Describes `argument`: its long name, else its own for a positional one, its long help where it has one, the
  /// value it takes, none for a flag, whose parser holds it false unless given, whether it must be named, and which
  /// runs take it: development ones alone for a development option (`GameDevelopmentOption`).
  fn describe_option(argument: &Arg) -> GameLaunchOptionDescription {
    let is_flag: bool = !argument.get_action().takes_values();
    let defaults: Vec<String> = argument
      .get_default_values()
      .iter()
      .map(|value| value.to_string_lossy().into_owned())
      .collect();

    GameLaunchOptionDescription {
      name: argument
        .get_long()
        .map_or_else(|| argument.get_id().to_string(), String::from),
      help: argument
        .get_long_help()
        .or_else(|| argument.get_help())
        .map(ToString::to_string)
        .unwrap_or_default(),
      value_name: argument
        .get_value_names()
        .filter(|_| !is_flag)
        .map(|names| names.iter().map(ToString::to_string).collect::<Vec<String>>().join(" ")),
      possible_values: if is_flag {
        Vec::new()
      } else {
        argument
          .get_possible_values()
          .iter()
          .filter(|value| !value.is_hide_set())
          .map(|value| String::from(value.get_name()))
          .collect()
      },
      default: (!is_flag && !defaults.is_empty()).then(|| defaults.join(",")),
      is_flag,
      is_required: argument.is_required_set(),
      availability: match GameDevelopmentOption::of_name(argument.get_id().as_str()) {
        Some(_) => GameAvailability::Development,
        None => GameAvailability::Release,
      },
    }
  }

  /// Describes every command a line of `console` runs, by whole name.
  pub(crate) fn describe_console(console: &GameConsole) -> GameConsoleDescription {
    GameConsoleDescription {
      commands: console.list_infos().into_iter().map(Self::describe_command).collect(),
    }
  }

  /// Describes the command `info` declares: its exposure the call its declaration exposes it as, where it does.
  fn describe_command(info: ConsoleCommandInfo) -> GameConsoleCommandDescription {
    GameConsoleCommandDescription {
      name: info.signature.format_name(),
      about: String::from(info.signature.about),
      availability: Self::describe_availability(info.signature.availability),
      usage: info.signature.format_usage(),
      input: info.signature.create_schema(),
      exposure: info.signature.exposure.map(|exposure| String::from(exposure.call)),
      answer: info.answer,
    }
  }

  /// Describes the read `signature` declares.
  fn describe_read(signature: &CommandSignature) -> GameReadDescription {
    GameReadDescription {
      name: signature.format_name(),
      about: String::from(signature.about),
      input: signature.create_schema(),
    }
  }

  /// The wire's name for the runs `availability` holds a command in.
  fn describe_availability(availability: CommandAvailability) -> GameAvailability {
    match availability {
      CommandAvailability::Release => GameAvailability::Release,
      CommandAvailability::Development => GameAvailability::Development,
    }
  }
}
