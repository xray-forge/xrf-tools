use std::path::{Path, PathBuf};
use std::str::FromStr;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_dds::{DdsEncodeAttempt, DdsEncodeCandidate, DdsEncoding, DdsFile, DdsMipChain, DdsMipmaps, Quality};
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::{WrittenFiles, format_path};
use xrf_image::{ImageFileReader, RgbaImage};
use xrf_output::OutputOptions;

use super::report::DdsConvertReport;
use crate::dds_encode_arguments::DdsEncodeArguments;

#[derive(Default)]
pub(crate) struct ConvertCommand;

impl GenericCommand for ConvertCommand {
  fn operation(&self) -> &'static str {
    "convert"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the DDS, PNG, TGA, JPEG or BMP file to read, told apart by its extension")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Convert a picture or a DDS file into a DDS file of another format and build its mip chain")
      .arg(
        Arg::new("dest")
          .help("Path of the DDS file to write, ending in .dds")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("format")
          .help("Format to write, one of the five that suit X-Ray textures")
          .long("format")
          .required(true)
          .value_parser(DdsEncodeCandidate::NAMES),
      );

    DdsEncodeArguments::declare(command, DdsEncodeArguments::CONVERT_MIP_FILTER)
      .arg(
        Arg::new("no-mipmaps")
          .help("Write only the base level, for a texture the engine never minifies")
          .long("no-mipmaps")
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("compare")
          .help("Also report the cost of every other candidate format, which takes four more encodes")
          .long("compare")
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("force")
          .help("Overwrite an existing DDS file. Without it, an existing file stops the run before the source is read")
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      )
  }

  /// Encodes one picture or texture and reports the cost of the format.
  ///
  /// The source is decoded and reduced once, and every candidate is encoded from the same levels, so a comparison
  /// differs only by format.
  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let source: &PathBuf = InputArgument::of(matches);
    let destination: &PathBuf = matches.get_one("dest").expect("Expected valid destination path");
    let candidate: DdsEncodeCandidate = Self::get_candidate(matches)?;
    let quality: Quality = DdsEncodeArguments::quality_of(matches);
    let output: OutputOptions = context.get_output().clone();

    Self::ensure_dds(destination)?;
    WrittenFiles::of_path(destination).ensure_free(matches.get_flag("force"))?;

    let base: RgbaImage = Self::read_base(source)?;

    if Self::is_cutting_blocks(&base, candidate) {
      xrf_output::warning!(
        output,
        "{}x{} is not a whole number of the {block}x{block} blocks of {}, so a renderer may refuse the texture",
        base.width(),
        base.height(),
        candidate.label(),
        block = DdsEncoding::BLOCK_SIZE
      );
    }

    if base.width().max(base.height()) > Self::MAX_SIDE {
      xrf_output::warning!(
        output,
        "{}x{} has a side over {} pixels, the most that Direct3D 11 takes, so a renderer may refuse the texture",
        base.width(),
        base.height(),
        Self::MAX_SIDE
      );
    }

    let chain: DdsMipChain = DdsMipChain::build(base, Self::get_mipmaps(matches))?;
    let levels: usize = chain.levels().len();

    let (written, compared): (DdsEncodeAttempt, Vec<DdsEncodeAttempt>) = if matches.get_flag("compare") {
      let written: DdsEncodeAttempt = DdsEncodeAttempt::measure(&chain, candidate, quality)?;

      // The other candidates are encoded only for their figures.
      let compared: Vec<DdsEncodeAttempt> = DdsEncodeCandidate::ALL
        .into_iter()
        .filter(|it| *it != candidate)
        .map(|it| DdsEncodeAttempt::measure(&chain, it, quality))
        .collect::<XrfResult<Vec<DdsEncodeAttempt>>>()?;

      (written, compared)
    } else {
      (DdsEncodeAttempt::measure_last(chain, candidate, quality)?, Vec::new())
    };

    // Last, so that a run which fails leaves nothing.
    written.file.write_to_path(destination)?;

    xrf_output::success!(
      output,
      "Converted {} to {} as {}, {} levels, {} bytes",
      format_path(source),
      format_path(destination),
      candidate.label(),
      levels,
      written.file_bytes
    );

    context.set_result(|| DdsConvertReport::new(source, destination, &written, &compared))?;

    Ok(())
  }
}

impl ConvertCommand {
  /// Longest side of a texture that Direct3D 11 takes, in pixels.
  const MAX_SIDE: u32 = 16_384;

  /// Refuses a destination whose extension names another format, such as the source picture itself.
  fn ensure_dds(destination: &Path) -> XrfResult {
    if XrayExtension::Dds.matches_path(destination) {
      return Ok(());
    }

    Err(XrfError::invalid(format!(
      "A texture is written as .dds, not '{}'",
      format_path(destination)
    )))
  }

  /// Reads the base level of a DDS file, or a picture in the format its extension names.
  fn read_base(source: &Path) -> XrfResult<RgbaImage> {
    if XrayExtension::Dds.matches_path(source) {
      return DdsFile::read_from_path(source)?.decode_rgba(0);
    }

    ImageFileReader::read_rgba(source)
  }

  /// Returns whether `candidate` is stored in blocks and a side of `base` ends inside one.
  fn is_cutting_blocks(base: &RgbaImage, candidate: DdsEncodeCandidate) -> bool {
    candidate != DdsEncodeCandidate::Rgba8
      && [base.width(), base.height()]
        .into_iter()
        .any(|side| !side.is_multiple_of(DdsEncoding::BLOCK_SIZE))
  }

  fn get_candidate(matches: &ArgMatches) -> XrfResult<DdsEncodeCandidate> {
    DdsEncodeCandidate::from_str(
      matches
        .get_one::<String>("format")
        .map(String::as_str)
        .unwrap_or_default(),
    )
  }

  fn get_mipmaps(matches: &ArgMatches) -> DdsMipmaps {
    if matches.get_flag("no-mipmaps") {
      return DdsMipmaps::Disabled;
    }

    DdsMipmaps::Filtered(DdsEncodeArguments::mip_filter_of(matches))
  }
}
