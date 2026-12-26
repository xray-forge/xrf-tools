use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_archive_pack::{ArchivePatchResult, ArchivePatcher};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_output::OutputOptions;

use crate::pack_patch::archive_patch_request::ArchivePatchRequest;
use crate::pack_patch::archive_patch_summary::ArchivePatchSummary;
use crate::{ArchiveVolumeArguments, ArchiveVolumeRequest};

/// Options a configuration file also sets, so clap refuses them beside `--config`.
const SELECTION_ARGUMENTS: [&str; 4] = ["include", "ignore", "exclude-extension", ArchiveVolumeArguments::HEADER];

#[derive(Default)]
pub(crate) struct PackPatchCommand;

impl GenericCommand for PackPatchCommand {
  fn operation(&self) -> &'static str {
    "pack-patch"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Installation, directory of volumes or gamedata tree to patch")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about(
        "Pack the changes a gamedata tree makes to an installation into overriding archive volumes: *.db, *.xdb \
        or *.xrfdb",
      )
      .arg(
        Arg::new("target")
          .help("Gamedata tree with the changes. The input's own loose gamedata by default")
          .long("target")
          .required(false)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("dry-run")
          .help("Report the difference without writing volumes")
          .long("dry-run")
          .required(false)
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("config")
          .help(
            "Path to the patching configuration (*.ltx or *.json), which describes the comparison scope and the \
            header",
          )
          .long("config")
          .required(false)
          .conflicts_with_all(SELECTION_ARGUMENTS)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("include")
          .help("Logical prefix to limit the comparison to, such as configs. Repeatable")
          .long("include")
          .required(false)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("ignore")
          .help("Logical prefix to leave out of the comparison. Repeatable")
          .long("ignore")
          .required(false)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("exclude-extension")
          .help("Extension pattern of files to leave out of the comparison, such as *.txt. Repeatable")
          .long("exclude-extension")
          .required(false)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("verify-payload")
          .help("Confirm every checksum match by comparing the contents")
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
