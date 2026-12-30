use std::path::{Path, PathBuf};

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xray_texture_build::TextureEncodedDescriptor;
use xray_thm::{ThmFile, ThmTextureEdit};
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_dds::{DdsFile, DdsMetadata};
use xrf_fs::{WrittenFiles, format_path};
use xrf_output::OutputOptions;

use super::report::ThmWriteReport;
use crate::thm_field_arguments::ThmFieldArguments;

#[derive(Default)]
pub(crate) struct WriteCommand;

impl GenericCommand for WriteCommand {
  fn operation(&self) -> &'static str {
    "write"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the DDS file to describe")
  }

  fn declare(&self, command: Command) -> Command {
    ThmFieldArguments::declare(
      command
        .about(
          "Write a complete texture descriptor for a DDS file. It takes the size and format of the file, the given \
            fields, and the SDK's defaults of a new file for the rest",
        )
        .arg(
          Arg::new("dest")
            .help("Path of the THM file to write. The one beside the DDS file by default")
            .short('d')
            .long("dest")
            .value_parser(value_parser!(PathBuf)),
        )
        .arg(
          Arg::new("force")
            .help(
              "Overwrite an existing THM file. Without it, an existing file stops the run before the DDS file is \
              read",
            )
            .short('f')
            .long("force")
            .action(ArgAction::SetTrue),
        )
        .arg(
          Arg::new("dry-run")
            .help("Report the descriptor without writing it")
            .long("dry-run")
            .action(ArgAction::SetTrue),
        ),
    )
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let source: &PathBuf = InputArgument::of(matches);
    let destination: PathBuf = matches
      .get_one::<PathBuf>("dest")
      .cloned()
      .unwrap_or_else(|| source.with_extension("thm"));
    let is_dry_run: bool = matches.get_flag("dry-run");
    let edit: ThmTextureEdit = ThmFieldArguments::of(matches)?;
    let output: OutputOptions = context.get_output().clone();

    WrittenFiles::of_path(&destination).ensure_free(matches.get_flag("force"))?;

    let descriptor: ThmFile = Self::describe(source, &edit)?;

    if !is_dry_run {
      descriptor.write_to_path(&destination)?;
    }

    context.set_result(|| ThmWriteReport::new(source, &destination, descriptor, is_dry_run))?;

    if is_dry_run {
      xrf_output::info!(
        output,
        "Dry run, nothing written, {} would describe {}",
        format_path(&destination),
        format_path(source)
      );
    } else {
      xrf_output::success!(
        output,
        "Wrote {} describing {}",
        format_path(&destination),
        format_path(source)
      );
    }

    Ok(())
  }
}

impl WriteCommand {
  /// Creates the descriptor of the texture at `source`, with the fields of `edit` set over it.
  fn describe(source: &Path, edit: &ThmTextureEdit) -> CommandResult<ThmFile> {
    let metadata: DdsMetadata = DdsFile::read_from_path(source)?.metadata();
    let mut descriptor: ThmFile = TextureEncodedDescriptor::of(&metadata, edit.format)?;

    edit.apply_to(&mut descriptor);

    Ok(descriptor)
  }
}
