use std::path::PathBuf;
use std::time::Instant;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::{InputArgument, LtxDialectArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_dds::ImageFormat;
use xrf_error::XrfError;
use xrf_fs::{WrittenFiles, format_path};
use xrf_ltx::Ltx;
use xrf_output::OutputOptions;
use xrf_sprite::{
  EquipmentSheet, EquipmentSpritePackOptions, EquipmentSpritePackResult, EquipmentSpritePacker, SpriteRunPrinter,
};

#[derive(Default)]
pub(crate) struct PackEquipmentCommand;

impl GenericCommand for PackEquipmentCommand {
  fn operation(&self) -> &'static str {
    "pack-equipment"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Directory with one icon per section")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Pack an equipment sprite from separate icon files")
      .arg(
        Arg::new("system-ltx")
          .help("Path to the system LTX file, or to a root directory of LTX files")
          .long("system-ltx")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("dest")
          .help("Path of the equipment sprite DDS file to write")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("gamedata")
          .help("Path to the gamedata directory to read resources from")
          .long("gamedata")
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("strict")
          .help("Fail if an icon cannot be read or placed, instead of skipping it")
          .long("strict")
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("force")
          .help(
            "Draw the icons over an existing sprite and keep the rest of it. Without it, an existing sprite stops the \
              run before anything is read",
          )
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      );

    LtxDialectArgument::declare(command)
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let system_ltx_path: &PathBuf = matches
      .get_one::<PathBuf>("system-ltx")
      .expect("Expected valid path to be provided for system-ltx");

    let source: &PathBuf = InputArgument::of(matches);

    let gamedata: Option<&PathBuf> = matches.get_one::<PathBuf>("gamedata");

    let output: &PathBuf = matches
      .get_one::<PathBuf>("dest")
      .expect("Expected valid output path to be provided");

    WrittenFiles::of_path(output).ensure_free(matches.get_flag("force"))?;

    let is_strict: bool = matches.get_flag("strict");

    let output_options: OutputOptions = context.get_output().clone();

    if !source.is_dir() {
      return Err(
        XrfError::invalid(format!(
          "Expected valid source directory containing DDS icons, got: {}",
          format_path(source)
        ))
        .into(),
      );
    }

    xrf_output::info!(output_options, "Packing the equipment sprite");
    xrf_output::info!(output_options, "System ltx: {}", format_path(system_ltx_path));
    xrf_output::info!(output_options, "Source icons directory: {}", format_path(source));
    xrf_output::info!(output_options, "Sprite file: {}", format_path(output));

    let started_at: Instant = Instant::now();
    let system_ltx: Ltx = Ltx::read_from_file_with_dialect(system_ltx_path, LtxDialectArgument::of(matches).as_ref())?;

    let options = EquipmentSpritePackOptions {
      listener: SpriteRunPrinter::new_listener(&output_options),
      job: CliJob::for_output(&output_options),
      ltx: system_ltx,
      source: source.into(),
      output_path: output.into(),
      gamedata: gamedata.cloned(),
      dds_compression_format: EquipmentSheet::FORMAT,
      is_strict,
    };

    let format: ImageFormat = options.dds_compression_format;

    xrf_output::verbose!(output_options, "DDS format: {format}");

    let result: EquipmentSpritePackResult = EquipmentSpritePacker::pack_sprites(options)?;

    SpriteRunPrinter::print_equipment_pack(&result, format, &output_options);

    context.set_result(|| &result)?;

    xrf_output::success!(
      output_options,
      "Saved the packed equipment sprite {} in {}",
      format_path(output),
      xrf_units::format_duration(started_at.elapsed())
    );

    Ok(())
  }
}
