use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::{InputArgument, JobsArgument};
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_error::XrfError;
use xrf_fs::format_path;
use xrf_output::OutputOptions;

use crate::import_xray::sound_import_report::SoundImportReport;
use crate::import_xray::sound_tree_import::SoundTreeImport;

/// Copies X-Ray sounds as they are, and writes their settings as rules.
#[derive(Default)]
pub(crate) struct ImportXrayCommand;

impl GenericCommand for ImportXrayCommand {
  fn operation(&self) -> &'static str {
    "import-xray"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to a game data tree or to its sounds directory")
  }

  fn list_examples(&self) -> &'static [CommandExample] {
    &[
      CommandExample {
        about: "Import the sounds of a game",
        line: "xrf-cli sound import-xray ./gamedata --dest ./tree",
      },
      CommandExample {
        about: "Write rules for the sounds of a tree into it, and copy nothing",
        line: "xrf-cli sound import-xray ./gamedata --dest ./gamedata --definitions-only",
      },
      CommandExample {
        about: "Import the sources of the SDK, and list what the settings do not hold",
        line: "xrf-cli sound import-xray ./rawdata/sounds --dest ./tree --report ./sounds.json",
      },
    ]
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about(
        "Copy X-Ray sounds, .ogg or the .wav of the SDK, and write the settings in their comments and .thm files as \
         rules in .ltx files",
      )
      .arg(
        Arg::new("dest")
          .help("Directory to write to. Sounds go under sounds/ and their rules under definitions/sounds/")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("force")
          .help(
            "Replace sounds that are already at the destination, and every .ltx file with a preset or a rule under \
             definitions/sounds/ there, those written by hand too",
          )
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("definitions-only")
          .help("Write the rules without the sounds, for a tree whose sounds stay where they are")
          .long("definitions-only")
          .action(ArgAction::SetTrue),
      );

    JobsArgument::declare(command)
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let destination: &PathBuf = matches.get_one::<PathBuf>("dest").expect("the destination is required");
    let is_definitions_only: bool = matches.get_flag("definitions-only");
    let output: OutputOptions = context.get_output().clone();
    let report: SoundImportReport = SoundTreeImport {
      destination,
      is_forced: matches.get_flag("force"),
      is_definitions_only,
    }
    .import(InputArgument::of(matches))?;

    for finding in &report.findings {
      xrf_output::error!(output, "{}: {}", finding.source, finding.message);
    }

    for sound in &report.defaults {
      xrf_output::warning!(output, "{sound}: has no settings of its own, so it has the defaults");
    }

    for file in &report.leftovers {
      xrf_output::warning!(
        output,
        "{file}: is not of this import, and its settings may change with the new rules"
      );
    }

    xrf_output::info!(
      output,
      "Imported {}{} of {} sound(s) into {}, with {} rule(s) and {} preset(s) in {} file(s)",
      if is_definitions_only { "the settings of " } else { "" },
      report.imported,
      report.checked,
      format_path(destination),
      report.rules,
      report.presets,
      report.definitions.len()
    );

    if !report.game_types.is_empty() {
      let types: Vec<String> = report
        .game_types
        .iter()
        .map(|(game_type, sounds)| format!("{game_type} {}", sounds.len()))
        .collect();

      xrf_output::info!(output, "Types for the AI, which are not kept: {}", types.join(", "));
    }

    if !report.qualities.is_empty() {
      xrf_output::info!(
        output,
        "Encoding qualities, which are not kept: {}",
        report.qualities.len()
      );
    }

    for file in &report.removed {
      xrf_output::info!(output, "Removed {file}, which this import does not write");
    }

    // Set before the failure becomes an outcome, so a partly failed run still reports what it wrote.
    context.set_result(|| &report)?;

    if !report.findings.is_empty() {
      return Err(
        XrfError::invalid(format!(
          "The import met {} error(s), and imported {} of {} sound(s)",
          report.findings.len(),
          report.imported,
          report.checked
        ))
        .into(),
      );
    }

    Ok(())
  }
}
