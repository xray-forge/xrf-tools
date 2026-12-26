use std::path::PathBuf;
use std::time::Instant;

use clap::{ArgMatches, Command};
use xrf_archive::ArchiveProject;
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_fs::format_path;
use xrf_output::OutputOptions;

use super::report::ArchiveInfoReport;

#[derive(Default)]
pub(crate) struct InfoCommand;

impl GenericCommand for InfoCommand {
  fn operation(&self) -> &'static str {
    "info"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to an archive volume or a directory containing volumes")
  }

  fn declare(&self, command: Command) -> Command {
    command.about("Describe an X-Ray archive volume or volume set")
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let started_at: Instant = Instant::now();
    let path: &PathBuf = InputArgument::of(matches);
    let output: OutputOptions = context.get_output().clone();

    let project: ArchiveProject = ArchiveProject::new(path)?;
    let (compressed, unpacked): (String, String) =
      xrf_units::format_bytes_pair(project.sum_compressed_size(), project.get_real_size());

    xrf_output::info!(output, "Archive root: {}", format_path(project.get_root()));
    // All volumes share one format: a set that mixes two is refused when it is opened.
    xrf_output::info!(
      output,
      "Volumes: {}{}",
      project.list_archives().len(),
      project
        .list_archives()
        .first()
        .map_or_else(String::new, |archive| format!(", {}", archive.format)),
    );
    xrf_output::info!(
      output,
      "Entries: {} file(s), {} directory record(s)",
      project.count_files(),
      project.count_directories()
    );
    xrf_output::info!(output, "Size: {compressed} compressed, {unpacked} unpacked");

    for archive in project.list_archives() {
      let (compressed, unpacked): (String, String) =
        xrf_units::format_bytes_pair(archive.get_compressed_size(), archive.get_real_size());

      xrf_output::verbose!(
        output,
        "  {}: {}, {} entry(s), {compressed} compressed, {unpacked} unpacked, root {}",
        format_path(&archive.path),
        archive.format,
        archive.entries,
        format_path(&archive.output_root_path),
      );
    }

    xrf_output::success!(
      output,
      "Read archive information in {}",
      xrf_units::format_duration(started_at.elapsed())
    );

    context.set_result(|| ArchiveInfoReport::new(&project))?;

    Ok(())
  }
}
