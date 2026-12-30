use std::path::PathBuf;
use std::str::FromStr;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_dds::{DdsEncodeAttempt, DdsEncodeCandidate, DdsFile, DdsMipChain, DdsMipmaps, Quality};
use xrf_error::XrfResult;
use xrf_fs::format_path;
use xrf_image::RgbaImage;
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
    CommandInput::path("Path to the DDS file to read")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Re-encode a DDS file into another format and rebuild its mip chain")
      .arg(
        Arg::new("dest")
          .help("Path of the DDS file to write")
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
  }

  /// Re-encodes one texture and reports the cost of the format.
  ///
  /// The source is decoded and reduced once, and every candidate is encoded from the same levels, so a comparison
  /// differs only by format.
  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let source: &PathBuf = InputArgument::of(matches);
    let destination: &PathBuf = matches.get_one("dest").expect("Expected valid destination path");
    let candidate: DdsEncodeCandidate = Self::get_candidate(matches)?;
    let quality: Quality = DdsEncodeArguments::quality_of(matches);
    let output: OutputOptions = context.get_output().clone();

    let base: RgbaImage = DdsFile::read_from_path(source)?.decode_rgba(0)?;
    let chain: DdsMipChain = DdsMipChain::build(base, Self::get_mipmaps(matches))?;
    let levels: usize = chain.levels().len();

    let (written, compared): (DdsEncodeAttempt, Vec<DdsEncodeAttempt>) = if matches.get_flag("compare") {
      let written: DdsEncodeAttempt = DdsEncodeAttempt::measure(&chain, candidate, quality)?;

      written.file.write_to_path(destination)?;

      // The other candidates are encoded only for their figures.
      let compared: Vec<DdsEncodeAttempt> = DdsEncodeCandidate::ALL
        .into_iter()
        .filter(|it| *it != candidate)
        .map(|it| DdsEncodeAttempt::measure(&chain, it, quality))
        .collect::<XrfResult<Vec<DdsEncodeAttempt>>>()?;

      (written, compared)
    } else {
      let written: DdsEncodeAttempt = DdsEncodeAttempt::measure_last(chain, candidate, quality)?;

      written.file.write_to_path(destination)?;

      (written, Vec::new())
    };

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
