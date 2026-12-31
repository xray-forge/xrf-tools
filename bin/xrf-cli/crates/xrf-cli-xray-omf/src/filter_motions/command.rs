use std::path::{Path, PathBuf};

use clap::{Arg, ArgAction, ArgGroup, ArgMatches, Command, value_parser};
use xray_omf::OmfFile;
use xrf_cli_core::arguments::{EditForceArgument, InputArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_error::XrfError;
use xrf_fs::format_path;
use xrf_output::OutputOptions;

use super::report::OmfFilterMotionsReport;

#[derive(Default)]
pub(crate) struct FilterMotionsCommand;

impl GenericCommand for FilterMotionsCommand {
  fn operation(&self) -> &'static str {
    "filter-motions"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the OMF file")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Keep only the selected motions of an OMF file")
      .arg(
        Arg::new("dest")
          .help("Path of the OMF file to write")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("keep")
          .help("Motion to keep, matched exactly. Repeatable")
          .short('k')
          .long("keep")
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("keep-prefix")
          .help("Prefix of the names of motions to keep. Repeatable")
          .long("keep-prefix")
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      // Either filter works alone; together they keep what either matches.
      .group(
        ArgGroup::new("filter")
          .args(["keep", "keep-prefix"])
          .required(true)
          .multiple(true),
      )
      .arg(
        Arg::new("dry-run")
          .help("Validate the change and report the result without writing any file")
          .long("dry-run")
          .action(ArgAction::SetTrue),
      );

    EditForceArgument::declare(command)
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let path: &PathBuf = InputArgument::of(matches);

    let destination: &PathBuf = matches
      .get_one::<PathBuf>("dest")
      .expect("Expected valid output path to be provided");

    EditForceArgument::ensure_free(matches, path, destination)?;

    let names: Vec<String> = Self::collect_values(matches, "keep");
    let prefixes: Vec<String> = Self::collect_values(matches, "keep-prefix");

    Self::filter_file(
      context,
      path,
      destination,
      &names,
      &prefixes,
      matches.get_flag("dry-run"),
    )?;

    Ok(())
  }
}

impl FilterMotionsCommand {
  fn collect_values(matches: &ArgMatches, id: &str) -> Vec<String> {
    matches
      .get_many::<String>(id)
      .map(|it| it.cloned().collect())
      .unwrap_or_default()
  }

  /// Filters the motions of one OMF file and writes the result to `destination`.
  fn filter_file(
    context: &mut CommandContext,
    path: &Path,
    destination: &Path,
    names: &[String],
    prefixes: &[String],
    is_dry_run: bool,
  ) -> CommandResult {
    let output: OutputOptions = context.get_output().clone();

    let mut omf_file: OmfFile = OmfFile::read_from_path(&path)?;
    let original_count: usize = omf_file.bank.motions.len();

    let removed_count: usize = omf_file
      .bank
      .retain_motions(|name| names.iter().any(|it| it == name) || prefixes.iter().any(|it| name.starts_with(it)))?;

    let retained_count: usize = original_count - removed_count;

    // Set before the refusal and the dry-run return, so a run that wrote nothing still reports the matched motions.
    context.set_result(|| OmfFilterMotionsReport::new(path, destination, &omf_file, original_count, is_dry_run))?;

    if retained_count == 0 {
      return Err(
        XrfError::invalid(format!(
          "Refused to filter {}, no motion matched the provided filters, {original_count} motions available",
          format_path(path)
        ))
        .into(),
      );
    }

    xrf_output::info!(
      output,
      "Filtered omf motions {}, {retained_count}/{original_count} kept",
      format_path(path)
    );

    xrf_output::verbose!(
      output,
      "Kept motions: {}",
      omf_file.bank.list_motion_names().collect::<Vec<_>>().join(",")
    );

    if is_dry_run {
      xrf_output::info!(
        output,
        "Dry run, nothing written, {} would receive {retained_count} motions",
        format_path(destination)
      );

      return Ok(());
    }

    omf_file.write_to_path(&destination)?;

    xrf_output::success!(output, "Filtered omf file written into {}", format_path(destination));

    Ok(())
  }
}
