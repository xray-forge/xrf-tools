use std::path::PathBuf;

use clap::{ArgMatches, Command};
use xrf_cli_core::arguments::{FurtherRootsArgument, InputArgument, JobsArgument};
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::report::ReportVerdict;
use xrf_fs::format_path;
use xrf_output::OutputOptions;
use xrf_report::Severity;
use xrf_units::format_duration;

use crate::verify::sound_verification::SoundVerification;
use crate::verify::sound_verify_report::SoundVerifyReport;

/// Checks that sounds decode, and that they and their definitions agree.
#[derive(Default)]
pub(crate) struct VerifyCommand;

impl GenericCommand for VerifyCommand {
  fn operation(&self) -> &'static str {
    "verify"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to a game data tree, the directory with sounds/ and definitions/ in it")
  }

  fn list_examples(&self) -> &'static [CommandExample] {
    &[
      CommandExample {
        about: "Check the sounds of a game",
        line: "xrf-cli sound verify ./gamedata",
      },
      CommandExample {
        about: "Check the sounds of a mod, whose definitions use sounds of the game",
        line: "xrf-cli sound verify ./mod --root ./gamedata",
      },
    ]
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command.about(
      "Check that every sound decodes, that definitions name sounds that are there, and that no two files or rules \
       compete for one sound",
    );

    JobsArgument::declare(FurtherRootsArgument::declare(command, "sounds and their definitions"))
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let path: &PathBuf = InputArgument::of(matches);
    let output: OutputOptions = context.get_output().clone();

    xrf_output::info!(output, "Verifying sounds in {}", format_path(path));

    let verification: SoundVerification = SoundVerification::run(path, &FurtherRootsArgument::of(matches))?;

    for finding in &verification.findings {
      let line: String = format!("{}: {}", finding.subject().unwrap_or("-"), finding.message());

      match finding.severity() {
        Severity::Failure => xrf_output::error!(output, "{line}"),
        Severity::Warning => xrf_output::warning!(output, "{line}"),
      }
    }

    xrf_output::info!(
      output,
      "Checked {} sound file(s), {} sound definition(s) and {} rule(s) in {}",
      verification.files,
      verification.sounds,
      verification.rules,
      format_duration(verification.duration)
    );

    let report: SoundVerifyReport = SoundVerifyReport::new(verification);

    // Set before the verdict becomes an outcome, so a failing check still reports its findings.
    context.set_result(|| &report)?;

    ReportVerdict::conclude(&output, report.get_report(), "Sound verification")
  }
}
