use std::process::ExitCode;
use std::time::{Duration, Instant};

use clap::error::ErrorKind;
use clap::{ArgMatches, Command};
use xrf_build_info::{BuildInfo, build_info};
use xrf_cli_core::arguments::{JobsArgument, ReportingArguments};
use xrf_cli_core::command::{CommandContext, CommandError, CommandGroup, CommandResult};
use xrf_cli_core::report::{CommandEnvelope, ReportingOptions};
use xrf_env_flags::{EnvFlag, EnvFlags};
use xrf_job::{ExecutionPlan, ExecutionRequest};

use crate::command_registry::CommandRegistry;

/// Builds the CLI from the registered commands and runs the one the caller chose.
///
/// This is the only place a command's outcome becomes an exit code and the only place the report is written, so a
/// failing run still reports itself when a report was requested. A failure ends with one final stderr line, which
/// `--silent` does not hide; it never goes to stdout, where it could corrupt a piped document.
pub(crate) fn run() -> ExitCode {
  let build: BuildInfo = build_info!();
  let groups: Vec<CommandGroup> = CommandRegistry::list_all();

  let mut application: Command = groups.iter().fold(
    ReportingArguments::declare(
      Command::new("xrf-cli")
        .about("XRF forge CLI tools application")
        .version(get_short_version(&build))
        .long_version(build.to_string())
        .after_help(get_environment_help())
        .arg_required_else_help(true),
    ),
    |application, group| application.subcommand(group.init()),
  );

  // Parsed in place, so a conflict clap misses can still be raised as a clap error, with its format and exit code.
  let matches: ArgMatches = application.get_matches_mut();

  // Clap already answered an empty invocation and refused unknown subcommands, so a miss below means the registry and
  // the parser disagree.
  let Some((domain, domain_matches)) = matches.subcommand() else {
    unreachable!("clap matched no subcommand after requiring one")
  };

  let Some(group) = groups.iter().find(|group| group.slug == domain) else {
    unreachable!("clap matched '{domain}', which no registered domain declares")
  };

  let Some((operation, arguments)) = domain_matches.subcommand() else {
    unreachable!("clap matched no operation after requiring one")
  };

  let Some(command) = group.commands.iter().find(|command| command.operation() == operation) else {
    unreachable!("clap matched '{domain} {operation}', which no registered command declares")
  };

  // Global flags reach the operation's matches, so a conflicting pair written at two levels meets here.
  if let Some((first, second)) = ReportingArguments::find_conflicting_selection(arguments) {
    application
      .error(
        ErrorKind::ArgumentConflict,
        format!("the argument '{first}' cannot be used with '{second}'"),
      )
      .exit()
  }

  let reporting: ReportingOptions = ReportingArguments::of(arguments);
  let mut context: CommandContext = CommandContext::new(&reporting, build.clone());

  // Every command runs inside a pool, even without `--jobs`: `image` uses Rayon under the DDS and sprite work, and
  // Rayon's global pool has no bound. Without `--jobs` the pool takes the machine's default width.
  let requested: Option<ExecutionRequest> = JobsArgument::of(arguments);
  let plan: ExecutionPlan = requested.unwrap_or(ExecutionRequest::Auto).resolve();

  if requested.is_some() {
    JobsArgument::report(&reporting.output, &plan);
  }

  let started_at: Instant = Instant::now();
  // A pool that cannot start is an execution failure, and the command never runs.
  let outcome: CommandResult = plan
    .install(|| {
      xrf_profiler::scope!("command", &format!("{domain} {operation}"));

      command.execute(arguments, &mut context)
    })
    .unwrap_or_else(|error| Err(CommandError::Execution(error)));
  let duration: Duration = started_at.elapsed();

  let envelope: CommandEnvelope = CommandEnvelope::new(
    &build,
    vec![String::from(domain), String::from(operation)],
    &outcome,
    duration,
    &plan,
    context.take_result(),
  );

  let result: CommandResult = match envelope.publish(&reporting.destination) {
    Ok(()) => outcome,
    Err(publication_error) => {
      if let Err(error) = outcome {
        xrf_output::error!(reporting.output, "{error}");
      }

      Err(publication_error)
    }
  };

  match result {
    Ok(()) => ExitCode::SUCCESS,
    #[expect(
      clippy::print_stderr,
      reason = "the report was not published, so stderr is all that is left to say why"
    )]
    Err(error) => {
      eprintln!("{error}");

      ExitCode::from(error.exit_code())
    }
  }
}

/// Formats the version, build kind and commit as one line.
fn get_short_version(build: &BuildInfo) -> String {
  match build.short_commit() {
    Some(commit) => format!("{} ({}, {commit})", build.version, build.kind.as_str()),
    None => format!("{} ({})", build.version, build.kind.as_str()),
  }
}

/// Formats the environment variables the CLI reads, for the end of its help.
fn get_environment_help() -> String {
  let flags: Vec<&EnvFlag> = EnvFlags::list_read_by("xrf-cli");
  let width: usize = flags.iter().map(|flag| flag.name.len()).max().unwrap_or_default();
  let lines: Vec<String> = flags
    .iter()
    .map(|flag| format!("  {:width$}  {}", flag.name, flag.description.replace('`', "")))
    .collect();

  format!("Environment:\n{}", lines.join("\n"))
}
