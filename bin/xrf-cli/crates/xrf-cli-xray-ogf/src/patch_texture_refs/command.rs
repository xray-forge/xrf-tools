use std::path::{Path, PathBuf};

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xray_ogf::{OgfRefsPatchReport, OgfTextureRefsProcessor};
use xrf_cli_core::arguments::{EditForceArgument, InputArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_error::XrfResult;
use xrf_fs::format_path;
use xrf_output::OutputOptions;

#[derive(Default)]
pub(crate) struct PatchTextureRefsCommand;

impl GenericCommand for PatchTextureRefsCommand {
  fn operation(&self) -> &'static str {
    "patch-texture-refs"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the OGF file")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Rename a texture reference of an OGF visual")
      .arg(
        Arg::new("dest")
          .help("Path of the OGF file to write. The source file by default")
          .short('d')
          .long("dest")
          .required(false)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("from")
          .help("Texture reference to rename, matched exactly")
          .long("from")
          .required(true),
      )
      .arg(Arg::new("to").help("New texture reference").long("to").required(true))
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

    let from: &String = matches
      .get_one::<String>("from")
      .expect("Expected valid source texture reference to be provided");
    let to: &String = matches
      .get_one::<String>("to")
      .expect("Expected valid target texture reference to be provided");

    let destination: &Path = matches
      .get_one::<PathBuf>("dest")
      .map_or(path.as_path(), |it| it.as_path());

    EditForceArgument::ensure_free(matches, path, destination)?;

    let output: OutputOptions = context.get_output().clone();

    let report: OgfRefsPatchReport =
      Self::patch_file(&output, path, destination, from, to, matches.get_flag("dry-run"))?;

    context.set_result(|| &report)?;

    Ok(())
  }
}

impl PatchTextureRefsCommand {
  /// Renames a texture reference of one OGF file, preserving all other chunks byte for byte.
  ///
  /// The rename and its guards are in [`OgfTextureRefsProcessor`].
  fn patch_file(
    output: &OutputOptions,
    path: &Path,
    destination: &Path,
    from: &str,
    to: &str,
    is_dry_run: bool,
  ) -> XrfResult<OgfRefsPatchReport> {
    let report: OgfRefsPatchReport =
      OgfTextureRefsProcessor::patch_texture_refs_to_path(path, destination, from, to, is_dry_run)?;

    xrf_output::info!(
      output,
      "Patch ogf texture refs {}, '{}' -> '{}', existing [{}]",
      format_path(path),
      from,
      to,
      report.previous_refs.join(", ")
    );

    if report.is_dry_run {
      xrf_output::info!(
        output,
        "Dry run, nothing written, {} references would be renamed and {} would receive {} bytes instead of {}",
        report.patched_count,
        format_path(destination),
        report.patched_size,
        report.original_size
      );

      return Ok(report);
    }

    xrf_output::success!(
      output,
      "Renamed {} ogf texture references, written into {}",
      report.patched_count,
      format_path(destination)
    );

    Ok(report)
  }
}
