use std::path::PathBuf;
use std::time::Instant;

use clap::{Arg, ArgAction, ArgGroup, ArgMatches, Command};
use xrf_archive::{ArchiveFileDescriptor, ArchiveProject, ArchiveSharedPayload};
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_fs::format_path;
use xrf_output::OutputOptions;

use super::archive_entry_selection::ArchiveEntrySelection;
use super::archive_shared_payload_index::ArchiveSharedPayloadIndex;
use super::report::ArchiveListReport;

#[derive(Default)]
pub(crate) struct ListCommand;

impl GenericCommand for ListCommand {
  fn operation(&self) -> &'static str {
    "list"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to an archive volume or a directory containing volumes")
  }

  fn declare(&self, command: Command) -> Command {
    command
      .about("List the merged entries in an X-Ray archive volume or volume set")
      .arg(
        Arg::new("files")
          .help("List files only, excluding directory records")
          .long("files")
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("directories")
          .help("List directory records only, excluding files")
          .long("directories")
          .action(ArgAction::SetTrue),
      )
      .group(ArgGroup::new("entry-kind").args(["files", "directories"]))
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let started_at: Instant = Instant::now();
    let path: &PathBuf = InputArgument::of(matches);
    let output: OutputOptions = context.get_output().clone();

    let project: ArchiveProject = ArchiveProject::new(path)?;
    let entries: Vec<&ArchiveFileDescriptor> = ArchiveEntrySelection::of(matches).select(&project);

    // Derived over the whole table once, whatever the selection: a filtered listing still says what each of its
    // entries shares with entries it left out.
    let shared: Vec<ArchiveSharedPayload> = project.list_shared_payloads();
    let shared: ArchiveSharedPayloadIndex<'_> = ArchiveSharedPayloadIndex::new(&shared);

    for entry in &entries {
      if context.is_verbose() {
        let (compressed, unpacked): (String, String) =
          xrf_units::format_bytes_pair(entry.size_compressed, entry.size_real);

        xrf_output::info!(
          output,
          "{} [{compressed} stored, {unpacked} unpacked, {}, {}{}]",
          entry.name,
          entry.coding,
          format_path(&project.get_volume_of(entry)?.path),
          shared.describe_others_of(entry),
        );
      } else {
        xrf_output::info!(output, "{}", entry.name);
      }
    }

    xrf_output::success!(
      output,
      "Listed {} entr{} in {}",
      entries.len(),
      if entries.len() == 1 { "y" } else { "ies" },
      xrf_units::format_duration(started_at.elapsed())
    );

    context.set_result(|| ArchiveListReport::new(&project, &entries, &shared))?;

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xrf_cli_core::command::GenericCommand;

  use super::ListCommand;

  #[test]
  fn rejects_conflicting_entry_kind_filters() {
    assert!(
      ListCommand
        .init()
        .try_get_matches_from(["list", "archive.db", "--files", "--directories"])
        .is_err()
    );
  }
}
