use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_dds::{DdsMipmaps, ImageFormat};
use xrf_error::XrfError;
use xrf_extension::XrayExtension;
use xrf_fs::{WrittenFiles, format_path};
use xrf_output::OutputOptions;
use xrf_texture::{CropTextureOptions, CropTextureProcessor, CropTextureResult};

use super::report::DdsCropReport;

#[derive(Default)]
pub(crate) struct CropCommand;

impl GenericCommand for CropCommand {
  fn operation(&self) -> &'static str {
    "crop"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the DDS file to read")
  }

  fn declare(&self, command: Command) -> Command {
    command
      .about("Crop a rectangular region of a DDS file into a new DDS or PNG file")
      .arg(
        Arg::new("dest")
          .help("Path of the file to write, ending in .dds or .png")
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
          .help("Width to scale the region to, letterboxed to keep its aspect ratio")
          .long("fit-width")
          .requires("fit-height")
          .value_parser(value_parser!(u32)),
      )
      .arg(
        Arg::new("fit-height")
          .help("Height to scale the region to, letterboxed to keep its aspect ratio")
          .long("fit-height")
          .requires("fit-width")
          .value_parser(value_parser!(u32)),
      )
      .arg(
        Arg::new("force")
          .help("Overwrite an existing file. Without it, an existing file stops the run before the source is read")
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

    if !XrayExtension::Dds.matches_path(output_path) && !XrayExtension::Png.matches_path(output_path) {
      return Err(
        XrfError::invalid(format!(
          "A region is written as .dds or .png, not '{}'",
          format_path(output_path)
        ))
        .into(),
      );
    }

    WrittenFiles::of_path(output_path).ensure_free(matches.get_flag("force"))?;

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
      // A cropped region is packed from its base level, so a mip chain would only cost space.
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
