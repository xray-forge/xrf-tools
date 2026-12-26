use clap::{Arg, ArgMatches, Command, value_parser};
use xrf_job::{ExecutionPlan, ExecutionRequest};
use xrf_output::OutputOptions;

use crate::arguments::OptionalArgument;

/// `--jobs` flag of a command that has parallel work to bound.
///
/// It is declared per command rather than globally, so the generated reference shows it only where it has an effect.
pub struct JobsArgument;

impl JobsArgument {
  const NAME: &'static str = "jobs";

  /// Declares `--jobs` on `command`, whose whole parallel work must stay within the resulting plan.
  pub fn declare(command: Command) -> Command {
    command.arg(
      Arg::new(Self::NAME)
        .help("Number of parallel workers: 'auto', a count, or a share of the machine such as '50%'")
        .short('j')
        .long(Self::NAME)
        .required(false)
        .value_name("JOBS")
        .num_args(1)
        .default_value("auto")
        .value_parser(value_parser!(ExecutionRequest)),
    )
  }

  /// Returns the requested width, or `None` for a command without the flag.
  pub fn of(matches: &ArgMatches) -> Option<ExecutionRequest> {
    OptionalArgument::read::<ExecutionRequest>(matches, Self::NAME).copied()
  }

  /// Prints the worker count of the run, for a command with `--jobs`.
  ///
  /// It prints at normal verbosity, since reproducing a problem needs the count.
  pub fn report(output: &OutputOptions, plan: &ExecutionPlan) {
    xrf_output::info!(
      output,
      "Workers: {} ({})",
      plan.get_workers(),
      plan.get_origin().as_str()
    );
  }
}
