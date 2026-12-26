use serde::Serialize;
use serde_json::Value;
use xrf_build_info::BuildInfo;
use xrf_output::{OutputKind, OutputOptions};

use crate::command::CommandResult;
use crate::report::ReportingOptions;

/// Output, build and structured result of one command run.
///
/// The reporting flags are resolved once for the process. A command deposits its result here rather than returning it,
/// so a failed check still reports its findings.
///
/// Parallel workers never receive the context: they take [`OutputOptions`] clones or [`xrf_output::OutputSequence`]
/// slots, and the coordinating thread deposits one result after joining them.
pub struct CommandContext {
  build: BuildInfo,
  is_result_requested: bool,
  output: OutputOptions,
  result: Option<Value>,
}

impl CommandContext {
  /// Creates the context of a run of the binary `build` describes, with no result yet.
  pub fn new(reporting: &ReportingOptions, build: BuildInfo) -> Self {
    Self {
      build,
      is_result_requested: reporting.destination.is_requested(),
      output: reporting.output.clone(),
      result: None,
    }
  }

  /// Returns the running binary's build, for a file stamped with the tool's version.
  ///
  /// `build_info!` expanded in a command's own crate would describe that library instead.
  pub const fn get_build(&self) -> &BuildInfo {
    &self.build
  }

  /// Returns the output for the run's human-facing messages.
  pub const fn get_output(&self) -> &OutputOptions {
    &self.output
  }

  /// Returns whether the run is verbose, for a line whose shape changes with it.
  ///
  /// A line that only adds detail uses `xrf_output::verbose!` instead.
  pub fn is_verbose(&self) -> bool {
    self.output.is_visible(OutputKind::Verbose)
  }

  /// Deposits the command's result for the report, if one was requested.
  ///
  /// `build` runs only when a report was requested. Call it before returning a failed check too, since its findings are
  /// what the report is for.
  pub fn set_result<T: Serialize>(&mut self, build: impl FnOnce() -> T) -> CommandResult {
    if self.is_result_requested {
      self.result = Some(serde_json::to_value(build())?);
    }

    Ok(())
  }

  /// Takes the deposited result, leaving the context empty.
  pub fn take_result(&mut self) -> Option<Value> {
    self.result.take()
  }
}

#[cfg(test)]
mod tests {
  use clap::Command;
  use serde_json::json;
  use xrf_build_info::build_info;
  use xrf_output::OutputVerbosity;

  use crate::arguments::ReportingArguments;
  use crate::command::CommandContext;

  fn context(arguments: &[&str]) -> CommandContext {
    let matches = ReportingArguments::declare(Command::new("xrf-cli").no_binary_name(true))
      .try_get_matches_from(arguments)
      .expect("reporting arguments to parse");

    CommandContext::new(&ReportingArguments::of(&matches), build_info!())
  }

  #[test]
  fn keeps_the_result_a_command_deposited() {
    let mut context: CommandContext = context(&["--json"]);

    context
      .set_result(|| json!({ "volumes": 2 }))
      .expect("result to serialize");

    assert_eq!(context.take_result(), Some(json!({ "volumes": 2 })));
    assert_eq!(context.take_result(), None, "a taken result does not come back");
  }

  #[test]
  fn does_not_build_a_result_nobody_asked_for() {
    let mut context: CommandContext = context(&[]);
    let mut is_built: bool = false;

    context
      .set_result(|| {
        is_built = true;

        json!({ "volumes": 2 })
      })
      .expect("result to be skipped");

    assert!(!is_built, "a payload nobody reads must not be assembled");
    assert_eq!(context.take_result(), None);
  }

  #[test]
  fn carries_the_output_the_run_resolved() {
    assert_eq!(
      context(&["--silent"]).get_output().get_verbosity(),
      OutputVerbosity::Silent
    );
    assert_eq!(context(&[]).get_output().get_verbosity(), OutputVerbosity::Normal);
    assert!(context(&["--verbose"]).is_verbose());
    assert!(!context(&[]).is_verbose());
  }
}
