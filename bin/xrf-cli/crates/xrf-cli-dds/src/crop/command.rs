use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_dds::{DdsMipmaps, ImageFormat};
use xrf_output::OutputOptions;
use xrf_texture::{CropTextureOptions, CropTextureProcessor, CropTextureResult};
use xrf_utils::{WrittenFiles, format_path};

use super::report::DdsCropReport;

#[derive(Default)]
pub(crate) struct CropCommand;

impl GenericCommand for CropCommand {
  fn operation(&self) -> &'static str {
    "crop"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the dds file to read the region from")
  }

  fn declare(&self, command: Command) -> Command {
    command
      .about("Crop a rectangular region out of a DDS file into a new DDS file")
      .arg(
        Arg::new("dest")
          .help("Path of the dds file to write")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("x")
          .help("Left edge of the region, in pixels")
          .long("x")
          .required(true)
          .value_parser(value_parser!(u32)),
      )
      .arg(
        Arg::new("y")
          .help("Top edge of the region, in pixels")
          .long("y")
          .required(true)
          .value_parser(value_parser!(u32)),
      )
      .arg(
        Arg::new("width")
          .help("Width of the region, in pixels")
          .long("width")
          .required(true)
          .value_parser(value_parser!(u32)),
      )
      .arg(
        Arg::new("height")
          .help("Height of the region, in pixels")
          .long("height")
          .required(true)
          .value_parser(value_parser!(u32)),
      )
      .arg(
        Arg::new("fit-width")
          .help("Scale the cropped region to this width, preserving aspect and letterboxing")
          .long("fit-width")
          .requires("fit-height")
          .value_parser(value_parser!(u32)),
      )
      .arg(
        Arg::new("fit-height")
          .help("Scale the cropped region to this height, preserving aspect and letterboxing")
          .long("fit-height")
          .requires("fit-width")
          .value_parser(value_parser!(u32)),
      )
      .arg(
        Arg::new("force")
          .help("Overwrite the dds file where it already exists; without it, one there is refused before reading")
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      )
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let source: &PathBuf = InputArgument::of(matches);
    let output_path: &PathBuf = matches
      .get_one::<PathBuf>("dest")
      .expect("Expected valid output path to be provided");

    let x: u32 = *matches.get_one::<u32>("x").expect("Expected valid x");
    let y: u32 = *matches.get_one::<u32>("y").expect("Expected valid y");
    let width: u32 = *matches.get_one::<u32>("width").expect("Expected valid width");
    let height: u32 = *matches.get_one::<u32>("height").expect("Expected valid height");

    let output: OutputOptions = context.get_output().clone();

    WrittenFiles::of_path(output_path).assert_free(matches.get_flag("force"))?;

    let options: CropTextureOptions = CropTextureOptions {
      source: source.clone(),
      output_path: output_path.clone(),
      x,
      y,
      width,
      height,
      fit_width: matches.get_one::<u32>("fit-width").copied(),
      fit_height: matches.get_one::<u32>("fit-height").copied(),
      dds_compression_format: ImageFormat::BC3RgbaUnorm,
      // A cropped region is packing input read at its base level, so a mip chain would only cost
      // space.
      dds_mipmaps: DdsMipmaps::Disabled,
    };

    let result: CropTextureResult = CropTextureProcessor::crop(&options)?;

    if let Some((fit_width, fit_height)) = options.get_fit() {
      xrf_output::info!(
        output,
        "Fitting cropped {width}x{height} region into {fit_width}x{fit_height}"
      );
    }

    context.set_result(|| DdsCropReport::new(&options, &result))?;

    xrf_output::success!(
      output,
      "Wrote {}x{} region from {}:{} of {} to {}",
      result.width,
      result.height,
      x,
      y,
      format_path(source),
      format_path(output_path)
    );

    Ok(())
  }
}
