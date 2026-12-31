use std::path::PathBuf;
use std::time::Instant;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::{InputArgument, LinkPolicyArgument, LtxDialectArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_dds::{DdsFile, DdsMetadata, ImageFormat};
use xrf_fs::{create_dir_all, format_path};
use xrf_ltx::Ltx;
use xrf_output::OutputOptions;
use xrf_sprite::{EquipmentSpriteUnpackOptions, EquipmentSpriteUnpacker, SpriteRunPrinter};

use super::report::SpriteEquipmentUnpackReport;

#[derive(Default)]
pub(crate) struct UnpackEquipmentCommand;

impl GenericCommand for UnpackEquipmentCommand {
  fn operation(&self) -> &'static str {
    "unpack-equipment"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the equipment sprite DDS file")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Unpack an equipment sprite into separate icon files")
      .arg(
        Arg::new("system-ltx")
          .help("Path to the system LTX file, or to a root directory of LTX files")
          .long("system-ltx")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("dest")
          .help("Directory to write the icons into")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("force")
          .help("Overwrite existing icons. Without it, an existing one stops the run before the sheet is read")
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      );

    LinkPolicyArgument::declare(LtxDialectArgument::declare(command))
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let system_ltx_path: &PathBuf = matches
      .get_one::<PathBuf>("system-ltx")
      .expect("Expected valid path to be provided for system-ltx");

    let source: &PathBuf = InputArgument::of(matches);

    let output: &PathBuf = matches
      .get_one::<PathBuf>("dest")
      .expect("Expected valid output directory path to be provided");

    let output_options: OutputOptions = context.get_output().clone();

    let started_at: Instant = Instant::now();
    let is_forced: bool = matches.get_flag("force");

    let system_ltx: Ltx = Ltx::read_from_file_with_dialect(system_ltx_path, LtxDialectArgument::of(matches).as_ref())?;

    EquipmentSpriteUnpacker::ensure_free(&system_ltx, output, is_forced)?;

    xrf_output::info!(output_options, "Opening DDS file: {}", format_path(source));

    let source_file: DdsFile = DdsFile::read_from_path(source)?;
    let metadata: DdsMetadata = source_file.metadata();

    xrf_output::info!(
      output_options,
      "Source DDS file details: {}x{}, mip-maps: {}, format: {:?}",
      metadata.width,
      metadata.height,
      metadata.declared_mipmap_levels.unwrap_or(0),
      metadata.dx10_format
    );

    let source_dds = source_file.decode_rgba(0)?;

    xrf_output::info!(
      output_options,
      "Unpacking the equipment sprite into: {}",
      format_path(output)
    );

    create_dir_all(output)?;

    let unpacked: u32 = EquipmentSpriteUnpacker::unpack_sprites(EquipmentSpriteUnpackOptions {
      listener: SpriteRunPrinter::new_listener(&output_options),
      job: CliJob::for_output(&output_options),
      ltx: system_ltx,
      source: source_dds,
      output_path: output.into(),
      dds_compression_format: ImageFormat::BC3RgbaUnorm,
      link_policy: LinkPolicyArgument::of(matches),
      is_forced,
    })?;

    SpriteRunPrinter::print_equipment_unpack(unpacked, &output_options);

    context.set_result(|| SpriteEquipmentUnpackReport::new(source, system_ltx_path, output, &metadata))?;

    xrf_output::success!(
      output_options,
      "Unpacked the equipment sprite into icons named by its LTX sections in {}",
      xrf_units::format_duration(started_at.elapsed())
    );

    Ok(())
  }
}
