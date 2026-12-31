use std::path::{Path, PathBuf};

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xray_omf::OmfFile;
use xray_skeleton::{SkeletonMotion, SkeletonMotionFlag};
use xrf_cli_core::arguments::{EditForceArgument, InputArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_fs::format_path;
use xrf_output::OutputOptions;

use super::report::OmfDuplicateMotionReport;

#[derive(Default)]
pub(crate) struct DuplicateMotionCommand;

impl GenericCommand for DuplicateMotionCommand {
  fn operation(&self) -> &'static str {
    "duplicate-motion"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the OMF file")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Copy a motion of an OMF file under a new name")
      .arg(
        Arg::new("dest")
          .help("Path of the OMF file to write. The source file by default")
          .short('d')
          .long("dest")
          .required(false)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("from")
          .help("Motion to copy, matched exactly")
          .long("from")
          .required(true),
      )
      .arg(Arg::new("to").help("Name of the copy").long("to").required(true))
      .arg(
        Arg::new("play-once")
          .help("Turn off looping in the copy, so it plays once")
          .long("play-once")
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("dry-run")
          .help("Validate the copy and report the result without writing any file")
          .long("dry-run")
          .action(ArgAction::SetTrue),
      );

    EditForceArgument::declare(command)
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let path: &PathBuf = InputArgument::of(matches);

    let from: &String = matches
      .get_one::<String>("from")
      .expect("Expected valid source motion name to be provided");
    let to: &String = matches
      .get_one::<String>("to")
      .expect("Expected valid target motion name to be provided");

    let destination: &Path = matches
      .get_one::<PathBuf>("dest")
      .map_or(path.as_path(), |it| it.as_path());

    EditForceArgument::ensure_free(matches, path, destination)?;

    let play_once: bool = matches.get_flag("play-once");
    let is_dry_run: bool = matches.get_flag("dry-run");
    let output: OutputOptions = context.get_output().clone();

    let mut omf_file: OmfFile = OmfFile::read_from_path(path)?;

    let copy: &mut SkeletonMotion = omf_file.bank.duplicate_motion(from, to)?;

    if play_once {
      copy.definition.flags |= SkeletonMotionFlag::StopAtEnd.mask();
    }

    if is_dry_run {
      xrf_output::info!(
        output,
        "Dry run, nothing written, motion '{}' would be copied to '{}'{} in {}",
        from,
        to,
        if play_once { ", playing once" } else { "" },
        format_path(destination)
      );
    } else {
      omf_file.write_to_path(&destination)?;

      xrf_output::success!(
        output,
        "Copied motion '{}' to '{}'{}, written into {}",
        from,
        to,
        if play_once { ", playing once" } else { "" },
        format_path(destination)
      );
    }

    context
      .set_result(|| OmfDuplicateMotionReport::new(path, destination, &omf_file, from, to, play_once, is_dry_run))?;

    Ok(())
  }
}
