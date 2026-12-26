//! Test helpers that run a command as the CLI does.

use clap::ArgMatches;
use serde_json::Value;
use xrf_build_info::build_info;

use crate::arguments::ReportingArguments;
use crate::command::{CommandContext, CommandResult, GenericCommand};

/// Parses `arguments` with the reporting flags and runs `command`.
pub fn run_command<T: GenericCommand>(command: &T, arguments: &[String]) -> CommandResult {
  run_command_for_result(command, arguments).map(|_| ())
}

/// Runs a command and returns the result it deposited.
///
/// Pass `--json` or `--report` in `arguments`; without one, no result is built.
pub fn run_command_for_result<T: GenericCommand>(command: &T, arguments: &[String]) -> CommandResult<Option<Value>> {
  let (verdict, result) = run_command_with_result(command, arguments);

  verdict.map(|()| result)
}

/// Runs a command and returns its verdict with the result it deposited, which a failed check has too.
pub fn run_command_with_result<T: GenericCommand>(command: &T, arguments: &[String]) -> (CommandResult, Option<Value>) {
  let matches: ArgMatches = match ReportingArguments::declare(command.init()).try_get_matches_from(arguments) {
    Ok(matches) => matches,
    Err(error) => return (Err(error.into()), None),
  };
  let mut context: CommandContext = CommandContext::new(&ReportingArguments::of(&matches), build_info!());
  let verdict: CommandResult = command.execute(&matches, &mut context);

  (verdict, context.take_result())
}
