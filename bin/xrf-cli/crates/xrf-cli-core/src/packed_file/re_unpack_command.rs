use std::marker::PhantomData;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use clap::{ArgMatches, Command};
use xrf_fs::format_path;
use xrf_output::OutputOptions;
use xrf_units::format_duration;

use crate::arguments::InputArgument;
use crate::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use crate::packed_file::{PackedFileArguments, PackedFileDestination, PackedFileFormat, PackedFileUnpackReport};
use crate::reports::FileConversionReport;

/// Reads one unpacked directory and writes it unpacked again, which proves the text round trip.
pub struct ReUnpackCommand<F>(PhantomData<F>);

impl<F> Default for ReUnpackCommand<F> {
  fn default() -> Self {
    Self(PhantomData)
  }
}

impl<F: PackedFileFormat> GenericCommand for ReUnpackCommand<F> {
  fn operation(&self) -> &'static str {
    "re-unpack"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path(format!("Unpacked {} directory", F::NOUN))
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command.about(format!(
      "Read an unpacked {} directory and write it unpacked again",
      F::NOUN
    ));
    let command: Command =
      PackedFileArguments::declare_dest(command, format!("Directory the re-unpacked {} is written to", F::NOUN));

    PackedFileArguments::declare_force(command)
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let path: &PathBuf = InputArgument::of(matches);
    let dest: &PathBuf = PackedFileArguments::dest_of(matches);
    let output: OutputOptions = context.get_output().clone();

    PackedFileDestination::require_free(dest, PackedFileArguments::is_forced(matches))?;

    xrf_output::info!(output, "Re-unpacking {} into {}", format_path(path), format_path(dest));

    let started_at: Instant = Instant::now();
    let file: F::File = F::import(path)?;
    let read_duration: Duration = started_at.elapsed();

    // Replaced whole, as unpack replaces it: exporting into the old directory would leave its stale files beside the
    // new.
    let unpacked: F::Unpacked = PackedFileDestination::write_directory(dest, |directory| F::export(&file, directory))?;
    let write_duration: Duration = started_at.elapsed() - read_duration;

    xrf_output::verbose!(output, "Imported in {}", format_duration(read_duration));
    xrf_output::verbose!(output, "Exported in {}", format_duration(write_duration));
    F::print_unpacked(&unpacked, &output);
    xrf_output::success!(
      output,
      "Re-unpacked {} in {}",
      format_path(dest),
      format_duration(started_at.elapsed())
    );

    context.set_result(|| {
      PackedFileUnpackReport::new(
        FileConversionReport::new(path, dest, read_duration, write_duration),
        unpacked,
      )
    })
  }
}
