use std::path::{Path, PathBuf};

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xray_omf::OmfFile;
use xrf_cli_core::arguments::{EditForceArgument, InputArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{format_path, read_file};
use xrf_output::OutputOptions;

use super::report::OmfRenameMotionsReport;

#[derive(Default)]
pub(crate) struct RenameMotionsCommand;

impl GenericCommand for RenameMotionsCommand {
  fn operation(&self) -> &'static str {
    "rename-motions"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the OMF file")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Rename the motions of an OMF file")
      .arg(
        Arg::new("dest")
          .help("Path of the OMF file to write")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("map")
          .help("Path to a JSON object that maps motion names to new ones")
          .short('m')
          .long("map")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("strict")
          .help("Fail unless the map covers every motion of the file")
          .long("strict")
          .action(ArgAction::SetTrue),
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

    let map_path: &PathBuf = matches
      .get_one::<PathBuf>("map")
      .expect("Expected valid map path to be provided");

    let destination: &PathBuf = matches
      .get_one::<PathBuf>("dest")
      .expect("Expected valid output path to be provided");

    EditForceArgument::ensure_free(matches, path, destination)?;

    Self::rename_file(
      context,
      path,
      destination,
      map_path,
      matches.get_flag("strict"),
      matches.get_flag("dry-run"),
    )?;

    Ok(())
  }
}

impl RenameMotionsCommand {
  /// Renames the motions of one OMF file and writes the result to `destination`.
  fn rename_file(
    context: &mut CommandContext,
    path: &Path,
    destination: &Path,
    map_path: &Path,
    is_strict: bool,
    is_dry_run: bool,
  ) -> CommandResult {
    let output: OutputOptions = context.get_output().clone();

    let renames: HashMap<String, String> = Self::read_map(map_path)?;
    let mut omf_file: OmfFile = OmfFile::read_from_path(&path)?;

    if is_strict && let Err(error) = Self::ensure_map_covers_all_motions(path, &omf_file, &renames) {
      // The refused run still reports the file's motion names, which the caller needs to complete the map.
      context.set_result(|| OmfRenameMotionsReport::new(path, destination, &omf_file, 0, is_dry_run))?;

      return Err(error.into());
    }

    let renamed_count: usize = omf_file.bank.rename_motions(&renames)?;

    // Set before the refusal and the dry-run return, so a run that wrote nothing still reports the resulting names.
    context.set_result(|| OmfRenameMotionsReport::new(path, destination, &omf_file, renamed_count, is_dry_run))?;

    if renamed_count == 0 {
      return Err(
        XrfError::invalid(format!(
          "Refused to rename {}, no motion matched the provided map",
          format_path(path)
        ))
        .into(),
      );
    }

    xrf_output::info!(
      output,
      "Renamed omf motions {}, {renamed_count}/{} renamed",
      format_path(path),
      omf_file.bank.motions.len()
    );

    xrf_output::verbose!(
      output,
      "Resulting motions: {}",
      omf_file.bank.list_motion_names().collect::<Vec<_>>().join(",")
    );

    if is_dry_run {
      xrf_output::info!(
        output,
        "Dry run, nothing written, {} would receive {renamed_count} renamed motions",
        format_path(destination)
      );

      return Ok(());
    }

    omf_file.write_to_path(&destination)?;

    xrf_output::success!(output, "Renamed omf file written into {}", format_path(destination));

    Ok(())
  }

  /// Reads the map of old to new names from a JSON file.
  fn read_map(map_path: &Path) -> XrfResult<HashMap<String, String>> {
    let content: Vec<u8> = read_file(map_path, "Motions rename map was not read")?;

    serde_json::from_slice(&content).map_err(|error| {
      XrfError::invalid(format!(
        "Motions rename map is not a valid JSON object of string to string: {}, error: {error}",
        format_path(map_path)
      ))
    })
  }

  /// Fails unless the map has an entry for every motion of the file.
  fn ensure_map_covers_all_motions(path: &Path, omf_file: &OmfFile, renames: &HashMap<String, String>) -> XrfResult {
    let uncovered: Vec<&str> = omf_file
      .bank
      .list_motion_names()
      .filter(|it| !renames.contains_key(*it))
      .collect();

    if !uncovered.is_empty() {
      return Err(XrfError::invalid(format!(
        "Refused to rename {} in strict mode, {} motions are missing from the map: {}",
        format_path(path),
        uncovered.len(),
        uncovered.join(",")
      )));
    }

    Ok(())
  }
}
