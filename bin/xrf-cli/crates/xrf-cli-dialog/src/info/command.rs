use clap::{Arg, ArgAction, ArgMatches, Command};
use xrf_cli_core::arguments::XrayRootsArguments;
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::report::ReportVerdict;
use xrf_output::OutputOptions;
use xrf_vfs::{XrayMountMode, XrayRoots};

use crate::dialog_project_opening::DialogProjectOpening;
use crate::info::dialog_sweep::DialogSweep;
use crate::info::dialog_sweep_result::DialogSweepResult;
use crate::info::dialog_sweep_stats::DialogSweepStats;
use crate::info::report::DialogInfoReport;

#[derive(Default)]
pub(crate) struct InfoCommand;

impl GenericCommand for InfoCommand {
  fn operation(&self) -> &'static str {
    "info"
  }

  fn input(&self) -> CommandInput {
    DialogProjectOpening::input()
  }

  fn declare(&self, command: Command) -> Command {
    command.about("Read dialog XML and report what it holds").arg(
      Arg::new("strict")
        .help("Answer with a check failure when anything was unreadable or off schema")
        .long("strict")
        .action(ArgAction::SetTrue),
    )
  }

  /// Reads every dialog file under the given roots and reports the stats and findings.
  ///
  /// Findings are warnings, so the command passes by default. `--strict` fails on them, for a CI step.
  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let is_strict: bool = matches.get_flag("strict");

    let output: OutputOptions = context.get_output().clone();
    let source: XrayMountMode = XrayRootsArguments::source_of(matches)?;
    let roots: XrayRoots = XrayRootsArguments::of(matches)?;

    xrf_output::info!(output, "Reading dialogs in {} ({source})", roots.describe());

    // Mounting fails on its own when a root is wrong, so no separate existence check is needed.
    let mut result: DialogSweepResult = DialogSweep::new(&roots, XrayRootsArguments::prefix_of(matches)).run()?;

    // A sweep that read nothing fails in either mode.
    if is_strict {
      result.report = result.report.into_strict();
    }

    Self::print_stats(&output, &result);
    ReportVerdict::print_findings(&output, &result.report);

    // Set before the verdict becomes an outcome, so a failing check still reports its findings.
    context.set_result(|| DialogInfoReport::new(&result.stats, &result.report))?;

    ReportVerdict::conclude(
      &output,
      &result.report,
      &format!("Reading dialogs in {}", roots.describe()),
    )
  }
}

impl InfoCommand {
  fn print_stats(output: &OutputOptions, result: &DialogSweepResult) {
    let stats: &DialogSweepStats = &result.stats;

    xrf_output::info!(
      output,
      "Swept {} files in {}, {} unreadable, {} archived",
      stats.files,
      xrf_units::format_duration(result.duration),
      stats.unreadable_files,
      stats.archived_files
    );
    xrf_output::info!(
      output,
      "Dialogs: {} total, {} with no phrases, {} with a priority",
      stats.dialogs,
      stats.dialogs_without_phrases,
      stats.dialogs_with_priority
    );
    xrf_output::info!(
      output,
      "Phrases: {} total, {} links, {} final, {} without text, {} outside a phrase list",
      stats.phrases,
      stats.links,
      stats.final_phrases,
      stats.phrases_without_text,
      stats.phrases_outside_phrase_list
    );

    if let Some(id) = &stats.largest_dialog_id {
      xrf_output::info!(
        output,
        "Largest dialog: {} with {} phrases",
        id,
        stats.largest_dialog_phrases
      );
    }

    for (label, counts) in [
      ("Encodings", &stats.encodings),
      ("Dialog elements", &stats.dialog_elements),
      ("Phrase elements", &stats.phrase_elements),
    ] {
      if let Some(rendered) = ReportVerdict::format_distribution(counts) {
        xrf_output::info!(output, "{label}: {rendered}");
      }
    }
  }
}
