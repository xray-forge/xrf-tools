use std::path::{Path, PathBuf};

use clap::{Arg, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::{InputArgument, LtxDialectArgument};
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::report::ReportVerdict;
use xrf_cli_core::terminal::CliJob;
use xrf_fs::format_path;
use xrf_job::JobHandle;
use xrf_ltx_project::{LtxProject, LtxProjectVerifyResult, LtxRunPrinter, LtxVerifyOptions};
use xrf_output::OutputOptions;
use xrf_report::Severity;
use xrf_units::format_duration;

use crate::ltx_installation::LtxInstallation;
use crate::ltx_project_opening::LtxProjectOpening;
use crate::verify::definition_report::DefinitionVerifyReport;
use crate::verify::definition_verification::DefinitionVerification;
use crate::verify::report::LtxVerifyReport;

#[derive(Default)]
pub(crate) struct VerifyCommand;

impl VerifyCommand {
  const SCHEMAS: &'static str = "schemas";

  /// Checks the definition files under `path` against the schema files under `schemas`.
  fn verify_definitions(
    path: &Path,
    schemas: &Path,
    output: &OutputOptions,
    context: &mut CommandContext,
  ) -> CommandResult {
    xrf_output::info!(output, "Verifying definitions in {}", format_path(path));

    let verification: DefinitionVerification = DefinitionVerification::run(path, schemas)?;

    for issue in &verification.schema_issues {
      xrf_output::error!(output, "{issue}");
    }

    for issue in &verification.issues {
      match issue.severity {
        Severity::Failure => xrf_output::error!(output, "{issue}"),
        Severity::Warning => xrf_output::warning!(output, "{issue}"),
      }
    }

    xrf_output::info!(
      output,
      "Checked {} files, {} definitions in {}",
      verification.files,
      verification.definitions,
      format_duration(verification.duration),
    );

    if !verification.is_complete {
      xrf_output::warning!(
        output,
        "References between definitions are not checked until every file reads"
      );
    }

    let report: DefinitionVerifyReport = DefinitionVerifyReport::new(&verification);

    ReportVerdict::print_findings(output, report.report());
    // Set before the verdict becomes an outcome, so a failing check still reports its findings.
    context.set_result(|| &report)?;

    ReportVerdict::conclude(output, report.report(), "Definition verification")
  }
}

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
      CommandExample {
        about: "Check definition files of the native game against the schemas it exports",
        line: "xrf-cli ltx verify ./gamedata/definitions --schemas ./schemas",
      },
    ]
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command.about("Verify LTX and INI configs");

    LtxDialectArgument::declare(command).arg(
      Arg::new(Self::SCHEMAS)
        .help(
          "Check the files as definitions of the native game, against the *.schema.ltx files in this directory, which \
           xrf-game export-schemas writes",
        )
        .long(Self::SCHEMAS)
        .required(false)
        .value_parser(value_parser!(PathBuf))
        .conflicts_with(LtxDialectArgument::NAME),
    )
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let path: &PathBuf = InputArgument::of(matches);

    let output: OutputOptions = context.get_output().clone();

    if let Some(schemas) = matches.get_one::<PathBuf>(Self::SCHEMAS) {
      return Self::verify_definitions(path, schemas, &output, context);
    }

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
