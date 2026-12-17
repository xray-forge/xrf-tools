use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_archive_pack::{ArchivePatchResult, ArchivePatcher};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_output::OutputOptions;

use crate::pack_patch::archive_patch_request::ArchivePatchRequest;
use crate::pack_patch::archive_patch_summary::ArchivePatchSummary;
use crate::{ArchiveVolumeArguments, ArchiveVolumeRequest};

/// Options a configuration file also carries, so naming both would leave the winner unstated.
const SELECTION_ARGUMENTS: [&str; 4] = ["include", "ignore", "exclude-extension", ArchiveVolumeArguments::HEADER];

#[derive(Default)]
pub(crate) struct PackPatchCommand;

impl GenericCommand for PackPatchCommand {
  fn operation(&self) -> &'static str {
    "pack-patch"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("What to patch: an installation, a directory of volumes, or a gamedata tree")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Pack what a gamedata tree changes about an installation into overriding archive volumes: *.db, *.xdb or *.xrfdb")
      .arg(
        Arg::new("target")
          .help("Tree the patch delivers; omit to use the loose gamedata of the input itself")
          .long("target")
          .required(false)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("dry-run")
          .help("Report the difference and write no volumes")
          .long("dry-run")
          .required(false)
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("config")
          .help("Path to a patching configuration describing the comparison scope and header, as *.ltx or *.json")
          .long("config")
          .required(false)
          .conflicts_with_all(SELECTION_ARGUMENTS)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("include")
          .help("Logical prefix the comparison is restricted to, such as configs, repeatable")
          .long("include")
          .required(false)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("ignore")
          .help("Logical prefix dropped from the comparison, repeatable")
          .long("ignore")
          .required(false)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("exclude-extension")
          .help("Extension pattern that keeps a file out of the comparison, such as *.txt, repeatable")
          .long("exclude-extension")
          .required(false)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("verify-payload")
          .help("Confirm every checksum match by comparing the payloads themselves")
          .long("verify-payload")
          .required(false)
          .action(ArgAction::SetTrue),
      );

    ArchiveVolumeArguments::declare(command, "patch")
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let output: OutputOptions = context.get_output().clone();
    let request: ArchivePatchRequest = ArchivePatchRequest::of(matches, output.clone())?;

    ArchivePatchSummary::describe_inputs(&output, &request.config, request.is_dry_run);

    if !request.is_dry_run {
      ArchiveVolumeRequest::warn_of_unstored_header(&output, &request.config.volume_settings);
    }

    // Which door runs is this flag's whole meaning, so it is spelled here rather than carried into the crate: the
    // patcher makes "does this write" a method name.
    let result: ArchivePatchResult = if request.is_dry_run {
      ArchivePatcher::compare_opt(&request.config, request.options)?
    } else {
      ArchivePatcher::patch_opt(&request.config, request.options)?
    };

    ArchivePatchSummary::describe_result(&output, &result);

    context.set_result(|| &result)?;

    Ok(())
  }
}
