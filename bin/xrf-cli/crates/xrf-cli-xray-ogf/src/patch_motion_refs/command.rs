use std::path::{Path, PathBuf};

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xray_ogf::{OgfMotionRefsProcessor, OgfRefsPatchReport};
use xrf_cli_core::arguments::{EditForceArgument, InputArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_error::XrfResult;
use xrf_fs::format_path;
use xrf_output::OutputOptions;

#[derive(Default)]
pub(crate) struct PatchMotionRefsCommand;

impl GenericCommand for PatchMotionRefsCommand {
  fn operation(&self) -> &'static str {
    "patch-motion-refs"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the OGF file")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Rewrite the motion references of an OGF visual")
      .arg(
        Arg::new("dest")
          .help("Path of the OGF file to write. The source file by default")
          .short('d')
          .long("dest")
          .required(false)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("refs")
          .help("Motion reference to store. Repeat to store several, in order")
          .long("refs")
          .required(true)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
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

    let motion_refs: Vec<String> = matches
      .get_many::<String>("refs")
      .expect("Expected valid motion refs to be provided")
      .cloned()
      .collect();

    let destination: &Path = matches
      .get_one::<PathBuf>("dest")
      .map_or(path.as_path(), |it| it.as_path());

    EditForceArgument::ensure_free(matches, path, destination)?;

    let output: OutputOptions = context.get_output().clone();

    let report: OgfRefsPatchReport =
      Self::report_patch_file(&output, path, destination, &motion_refs, matches.get_flag("dry-run"))?;

    context.set_result(|| &report)?;

    Ok(())
  }
}

impl PatchMotionRefsCommand {
  /// Rewrites the motion references of one OGF file, preserving all other chunks byte for byte.
  fn report_patch_file(
    output: &OutputOptions,
    path: &Path,
    destination: &Path,
    motion_refs: &[String],
    is_dry_run: bool,
  ) -> XrfResult<OgfRefsPatchReport> {
    let report: OgfRefsPatchReport =
      OgfMotionRefsProcessor::patch_motion_refs_to_path(path, destination, motion_refs, is_dry_run)?;

    xrf_output::info!(
      output,
      "Patch ogf motion refs {}, [{}] -> [{}]",
      format_path(path),
      report.previous_refs.join(", "),
      motion_refs.join(", ")
    );

    if report.is_dry_run {
      xrf_output::info!(
        output,
        "Dry run, nothing written, {} would receive {} bytes instead of {}",
        format_path(destination),
        report.patched_size,
        report.original_size
      );

      return Ok(report);
    }

    xrf_output::success!(output, "Ogf motion refs written into {}", format_path(destination));

    Ok(report)
  }
}
