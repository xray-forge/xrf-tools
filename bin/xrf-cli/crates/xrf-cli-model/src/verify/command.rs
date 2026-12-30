use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::{InputArgument, JobsArgument};
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::report::ReportVerdict;
use xrf_fs::format_path;
use xrf_output::OutputOptions;
use xrf_report::Severity;
use xrf_units::format_duration;

use crate::verify::model_verification::ModelVerification;
use crate::verify::model_verify_report::ModelVerifyReport;

/// Checks glTF models for what an export from an editor breaks, and against their definitions.
#[derive(Default)]
pub(crate) struct VerifyCommand;

impl GenericCommand for VerifyCommand {
  fn operation(&self) -> &'static str {
    "verify"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path(
      "Path to a glTF file (.glb or .gltf) or its definitions (.ltx), or to a directory of them, in one game data tree",
    )
  }

  fn list_examples(&self) -> &'static [CommandExample] {
    &[
      CommandExample {
        about: "Check one model after its export from Blender",
        line: "xrf-cli model verify ./models/meshes/dynamics/weapons/wpn_ak74/wpn_ak74.glb",
      },
      CommandExample {
        about: "Check every model of a mod that uses rigs and textures of the game",
        line: "xrf-cli model verify ./mod/meshes --root ./gamedata",
      },
    ]
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Check glTF models for what an export from Blender breaks, and that they have what their .ltx files name")
      .arg(
        Arg::new("root")
          .help("Root to search for definitions and textures, after the input's own tree. Repeatable")
          .long("root")
          .action(ArgAction::Append)
          .value_parser(value_parser!(PathBuf)),
      );

    JobsArgument::declare(command)
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let path: &PathBuf = InputArgument::of(matches);
    let roots: Vec<PathBuf> = matches
      .get_many::<PathBuf>("root")
      .map(|values| values.cloned().collect())
      .unwrap_or_default();
    let output: OutputOptions = context.get_output().clone();

    xrf_output::info!(output, "Verifying models in {}", format_path(path));

    let verification: ModelVerification = ModelVerification::run(path, &roots)?;

    for finding in &verification.findings {
      let line: String = format!("{}: {}", finding.subject().unwrap_or("-"), finding.message());

      match finding.severity() {
        Severity::Failure => xrf_output::error!(output, "{line}"),
        Severity::Warning => xrf_output::warning!(output, "{line}"),
      }
    }

    xrf_output::info!(
      output,
      "Checked {} glTF file(s) with {} clip(s), and the definitions of {} model(s), in {}",
      verification.files,
      verification.clips,
      verification.models,
      format_duration(verification.duration)
    );

    let report: ModelVerifyReport = ModelVerifyReport::new(verification);

    // Set before the verdict becomes an outcome, so a failing check still reports its findings.
    context.set_result(|| &report)?;

    ReportVerdict::conclude(&output, report.get_report(), "Model verification")
  }
}
