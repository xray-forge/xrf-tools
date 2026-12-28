use std::path::PathBuf;

use clap::{ArgMatches, Command};
use xrf_cli_core::arguments::{InputArgument, LtxDialectArgument};
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::report::ReportVerdict;
use xrf_cli_core::terminal::CliJob;
use xrf_fs::format_path;
use xrf_job::JobHandle;
use xrf_ltx_project::{LtxProject, LtxProjectVerifyResult, LtxRunPrinter, LtxVerifyOptions};
use xrf_output::OutputOptions;

use crate::ltx_installation::LtxInstallation;
use crate::ltx_project_opening::LtxProjectOpening;
use crate::verify::report::LtxVerifyReport;

#[derive(Default)]
pub(crate) struct VerifyCommand;

impl GenericCommand for VerifyCommand {
  fn operation(&self) -> &'static str {
    "verify"
  }

  fn input(&self) -> CommandInput {
    LtxInstallation::input()
  }

  fn list_examples(&self) -> &'static [CommandExample] {
    &[
      CommandExample {
        about: "Check the configs of a gamedata directory",
        line: "xrf-cli ltx verify ./gamedata/configs",
      },
      CommandExample {
        about: "Check an installed game with its DLTX patches",
        line: "xrf-cli ltx verify C:/Games/Anomaly --dltx",
      },
    ]
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command.about("Verify LTX and INI configs");

    LtxDialectArgument::declare(command)
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let path: &PathBuf = InputArgument::of(matches);

    let output: OutputOptions = context.get_output().clone();

    xrf_output::info!(output, "Verifying LTX configs in {}", format_path(path));

    // Created before the project is opened, so the reported total includes mounting and indexing, which is most of the
    // time for a cold installation.
    let job: JobHandle = CliJob::for_output(&output);

    // An installation is verified over every declared source: without its archives, archived includes would not resolve
    // and their sections would be reported missing.
    let project: LtxProject = LtxProjectOpening::open(path, matches, &output)?;
    LtxRunPrinter::print_verify_start(&project, &output);

    let result: LtxProjectVerifyResult = project.verify_entries_opt(
      LtxVerifyOptions::default()
        .with_job(job)
        .with_listener(LtxRunPrinter::new_listener(&output)),
    )?;

    LtxRunPrinter::print_verify_result(&project, &result, &output);
    let report: LtxVerifyReport = LtxVerifyReport::new(&project, &result);

    ReportVerdict::print_findings(&output, report.report());

    // Set before the verdict becomes an outcome, so a failing check still reports its findings.
    context.set_result(|| &report)?;

    ReportVerdict::conclude(&output, report.report(), "LTX verification")
  }
}
