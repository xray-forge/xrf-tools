use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command};
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandError, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_job::JobHandle;
use xrf_ltx_project::{LtxFilesFormatter, LtxFormatOptions, LtxProjectFormatResult, LtxRunPrinter};
use xrf_output::OutputOptions;

use crate::format::ltx_format_selection::LtxFormatSelection;
use crate::format::report::LtxFormatReport;

/// Number of declined configs named before the rest are counted.
const DECLINED_LIMIT: usize = 20;

#[derive(Default)]
pub(crate) struct FormatCommand;

impl GenericCommand for FormatCommand {
  fn operation(&self) -> &'static str {
    "format"
  }

  fn input(&self) -> CommandInput {
    CommandInput::paths("LTX files, or directories with them")
  }

  fn declare(&self, command: Command) -> Command {
    command.about("Format LTX and INI files").arg(
      Arg::new("check")
        .help("Check the formatting without writing files")
        .short('c')
        .long("check")
        .required(false)
        .action(ArgAction::SetTrue),
    )
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let paths: Vec<&PathBuf> = InputArgument::list_of(matches);

    let is_check: bool = matches.get_flag("check");

    let output: OutputOptions = context.get_output().clone();

    // Created before the files are discovered, so the reported total includes selecting them.
    let job: JobHandle = CliJob::for_output(&output);

    let selection: LtxFormatSelection = LtxFormatSelection::select(&paths)?;

    Self::report_selection(&output, &selection, is_check, paths.len());

    LtxRunPrinter::print_format_start(selection.files.len(), is_check, &output);

    let options: LtxFormatOptions = LtxFormatOptions::default().with_job(job);
    let result: LtxProjectFormatResult = if is_check {
      LtxFilesFormatter::check_format_opt(&selection.files, options)?
    } else {
      LtxFilesFormatter::format_opt(&selection.files, options)?
    };

    LtxRunPrinter::print_format_result(&result, is_check, &output);

    // Set in both modes, before a check's verdict becomes an outcome.
    context.set_result(|| LtxFormatReport::new(&result, &selection.declined))?;

    if is_check && result.invalid_files > 0 {
      return Err(CommandError::new_check_failed(result.invalid_files));
    }

    Ok(())
  }
}

impl FormatCommand {
  /// Prints the number of selected files and the archived configs that cannot be rewritten.
  ///
  /// The first [`DECLINED_LIMIT`] declined configs are named, so a run over an installation does not look complete.
  fn report_selection(output: &OutputOptions, selection: &LtxFormatSelection, is_check: bool, paths: usize) {
    xrf_output::info!(
      output,
      "{} {} ltx file(s) from {paths} provided path(s)",
      if is_check { "Checking" } else { "Formatting" },
      selection.files.len()
    );

    if selection.declined.is_empty() {
      return;
    }

    xrf_output::warning!(
      output,
      "Declined {} archived config(s), which cannot be rewritten in place:",
      selection.declined.len()
    );

    for declined in selection.declined.iter().take(DECLINED_LIMIT) {
      xrf_output::warning!(output, "  {declined}");
    }

    if selection.declined.len() > DECLINED_LIMIT {
      xrf_output::warning!(output, "  ... {} more", selection.declined.len() - DECLINED_LIMIT);
    }
  }
}
