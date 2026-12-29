use std::io::{self, Write};
use std::sync::Arc;

use clap::{Arg, Command, CommandFactory};
use xrf_game_command::{CommandAvailability, CommandSignature};
use xrf_game_console::ConsoleCommandInfo;
use xrf_game_presentation::GameConsole;
use xrf_game_state::GameDefinitions;
use xrf_game_wire::{
  GameAvailability, GameConsoleCommandDescription, GameConsoleDescription, GameDescription, GameLaunchDescription,
  GameLaunchOptionDescription, GameLaunchVerbDescription, GameReadDescription,
};
use xrf_logging::{LogFilter, LogLevels};

use crate::arguments::game_arguments::GameArguments;
use crate::description::game_definition_describer::GameDefinitionDescriber;
use crate::description::game_environment_describer::GameEnvironmentDescriber;
use crate::description::game_script_describer::GameScriptDescriber;
use crate::description::game_settings_describer::GameSettingsDescriber;
use crate::launch::windowed::game_development_option::GameDevelopmentOption;
use crate::run::game_run::GameRun;

/// Describes the interfaces of this build (`GameDescription`): the command line from its parser, the console from every
/// command registered, the reads from the list the control endpoint answers by, and the settings, the script API and
/// the definitions from their declarations.
///
/// It needs no game, window or data. `xrf-game help` prints the description, and the control endpoint answers the
/// bridge's `describe` with it.
pub struct GameDescriber;

impl GameDescriber {
  /// Describes this build. The console's `log level` gets log levels that are installed nowhere, which no description
  /// reads.
  pub fn describe() -> GameDescription {
    Self::describe_assembled(&GameRun::create_console(Arc::new(LogLevels::new(
      LogFilter::from_environment(),
    ))))
  }

  /// Describes this build, with the assembled `console` (`GameRun::create_console`).
  pub(crate) fn describe_assembled(console: &GameConsole) -> GameDescription {
    GameDescription {
      format_version: GameDescription::FORMAT_VERSION,
      launch: Self::describe_launch(),
      environment: GameEnvironmentDescriber::describe(),
      console: Self::describe_console(console),
      settings: GameSettingsDescriber::describe(),
      reads: GameRun::list_reads().iter().map(Self::describe_read).collect(),
      script: GameScriptDescriber::describe(),
      definitions: GameDefinitionDescriber::describe(&GameDefinitions::list_kinds().list()),
    }
  }

  /// Writes the `help` verb's answer to `output`: the description as indented JSON when `is_json`, else the same text
  /// as `--help`.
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

  /// Describes the command line from its built parser: the options of the bare command line, with `--help` and
  /// `--version`, then each verb with `help`, in the order the help lists them.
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

  /// Describes the options of `command`, without its positional arguments.
  fn describe_options(command: &Command) -> Vec<GameLaunchOptionDescription> {
    command
      .get_arguments()
      .filter(|argument| !argument.is_hide_set() && !argument.is_positional())
      .map(Self::describe_option)
      .collect()
  }

  /// Describes `argument`: its name, help, value, whether it is required, and the runs that take it.
  ///
  /// The name is the long one, or the id of a positional argument, and the long help wins over the short one. A flag
  /// has no value. Only development runs take a development option (`GameDevelopmentOption`).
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

  /// Describes every command of `console`, by whole name.
  pub(crate) fn describe_console(console: &GameConsole) -> GameConsoleDescription {
    GameConsoleDescription {
      commands: console.list_infos().into_iter().map(Self::describe_command).collect(),
    }
  }

  /// Describes the command that `info` declares, with the call that exposes it, if any.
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

  /// Describes the read that `signature` declares.
  fn describe_read(signature: &CommandSignature) -> GameReadDescription {
    GameReadDescription {
      name: signature.format_name(),
      about: String::from(signature.about),
      input: signature.create_schema(),
    }
  }

  /// Returns the wire's name for `availability`, the runs that take a command.
  fn describe_availability(availability: CommandAvailability) -> GameAvailability {
    match availability {
      CommandAvailability::Release => GameAvailability::Release,
      CommandAvailability::Development => GameAvailability::Development,
    }
  }
}
