use std::path::{Path, PathBuf};

use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{WrittenFiles, format_path};
use xrf_image::ImageFileReader;
use xrf_job::JobHandle;
use xrf_output::OutputOptions;
use xrf_texture::{
  GenerateBumpFormat, GenerateBumpGloss, GenerateBumpOptions, GenerateBumpProcessor, GenerateBumpResult,
};

use super::report::DdsMakeBumpReport;
use crate::dds_encode_arguments::DdsEncodeArguments;

#[derive(Default)]
pub(crate) struct MakeBumpCommand;

impl GenericCommand for MakeBumpCommand {
  fn operation(&self) -> &'static str {
    "make-bump"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the height map, whose colour channels are averaged")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Generate the `_bump` and `_bump#` textures of a bumped surface from a height map")
      .arg(
        Arg::new("dest")
          .help("Path of the texture the pair belongs to, without the `_bump` suffix and the extension")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("gloss-alpha")
          .help("Read the gloss from the height map's alpha channel, where the SDK's bump sources store it")
          .long("gloss-alpha")
          .conflicts_with_all(["gloss", "gloss-constant"])
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("gloss")
          .help("Path to a gloss mask, whose colour channels are averaged")
          .long("gloss")
          .conflicts_with("gloss-constant")
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("gloss-constant")
          .help("Gloss of the whole surface from 0 to 1, for a texture without a mask")
          .long("gloss-constant")
          .value_parser(value_parser!(f32)),
      )
      .arg(
        Arg::new("normal-map")
          .help("Path to a normal map to use instead of deriving one from the height map. Both must have the same size")
          .long("normal-map")
          .value_parser(value_parser!(PathBuf)),
      );

    DdsEncodeArguments::declare(command, DdsEncodeArguments::BUMP_MIP_FILTER)
      .arg(
        Arg::new("virtual-height")
          .help("Relief depth used to derive the normals, the descriptor's `bump_virtual_height`")
          .long("virtual-height")
          .default_value("0.05")
          .value_parser(value_parser!(f32)),
      )
      .arg(
        Arg::new("format")
          .help(
            "Format of both textures. The error in `_bump#` is measured against it. `bc7` loads on DX11 only, and a \
              rebuild from the descriptor writes `bc3` again",
          )
          .long("format")
          .default_value(GenerateBumpFormat::default().to_candidate().as_str())
          .value_parser(
            PossibleValuesParser::new(GenerateBumpFormat::ALL.map(|it| it.to_candidate().as_str())).map(
              |name: String| {
                GenerateBumpFormat::ALL
                  .into_iter()
                  .find(|it| it.to_candidate().as_str() == name)
                  .expect("Expected every possible value to name a bump format")
              },
            ),
          ),
      )
      .arg(
        Arg::new("force")
          .help("Overwrite an existing pair. Without it, either existing file stops the run before a picture is read")
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      )
  }

  /// Generates the bump pair and reports the result.
  ///
  /// A gloss too dark to show a specular response gives a warning and keeps the files, as in the SDK, because a matte
  /// surface may be intended.
  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let height: &PathBuf = InputArgument::of(matches);
    let destination: &PathBuf = matches.get_one("dest").expect("Expected valid destination path");
    let output: OutputOptions = context.get_output().clone();
    let format: GenerateBumpFormat = *matches
      .get_one::<GenerateBumpFormat>("format")
      .expect("Expected the format to have a default");
    let bump: PathBuf = GenerateBumpProcessor::bump_of(destination);

    Self::list_written(&bump).ensure_free(matches.get_flag("force"))?;

    // Printed before anything is written, so the user knows which renderers cannot load the pair.
    if format.to_candidate().is_refused_anywhere() {
      xrf_output::warning!(
        output,
        "Writing the pair as {}, which does not load on every renderer ({})",
        format.to_candidate().label(),
        format.to_candidate().support_summary()
      );
    }

    let options: GenerateBumpOptions = GenerateBumpOptions {
      job: JobHandle::inert(),
      bump,
      height: ImageFileReader::read_rgba(height)?,
      gloss: Self::get_gloss(matches)?,
      normal_map: match matches.get_one::<PathBuf>("normal-map") {
        Some(path) => Some(ImageFileReader::read_rgba(path)?),
        None => None,
      },
      virtual_height: *matches
        .get_one::<f32>("virtual-height")
        .expect("Expected valid virtual height"),
      mip_filter: DdsEncodeArguments::mip_filter_of(matches),
      format,
      quality: DdsEncodeArguments::quality_of(matches),
    };

    let result: GenerateBumpResult = GenerateBumpProcessor::generate(&options)?;

    xrf_output::success!(
      output,
      "Generated {} and {} from {}",
      format_path(&result.bump),
      format_path(&result.companion),
      format_path(height)
    );

    if result.is_gloss_too_dark() {
      xrf_output::warning!(
        output,
        "Gloss power is {:.3}, below {:.1}: the surface will show almost no specular response",
        result.gloss_power,
        GenerateBumpResult::MINIMUM_GLOSS_POWER
      );
    }

    context.set_result(|| DdsMakeBumpReport::new(height, format, &result))?;

    Ok(())
  }
}

impl MakeBumpCommand {
  /// Returns both halves of the pair, which lie in one directory.
  fn list_written(bump: &Path) -> WrittenFiles {
    GenerateBumpProcessor::pair_paths(bump)
      .iter()
      .filter_map(|path| path.file_name())
      .fold(
        WrittenFiles::new(bump.parent().unwrap_or_else(|| Path::new(""))),
        |files, name| files.with_file(&name.to_string_lossy()),
      )
  }

  /// Reads the gloss of the pair: the height's alpha, a mask, or one constant level.
  fn get_gloss(matches: &ArgMatches) -> XrfResult<GenerateBumpGloss> {
    if matches.get_flag("gloss-alpha") {
      return Ok(GenerateBumpGloss::HeightAlpha);
    }

    if let Some(path) = matches.get_one::<PathBuf>("gloss") {
      return Ok(GenerateBumpGloss::Mask(ImageFileReader::read_rgba(path)?));
    }

    let level: f32 = matches
      .get_one::<f32>("gloss-constant")
      .copied()
      .unwrap_or(GenerateBumpOptions::DEFAULT_GLOSS);

    if !(0.0..=1.0).contains(&level) {
      return Err(XrfError::invalid(format!(
        "Gloss level {level} is outside the 0 to 1 range a gloss is measured in"
      )));
    }

    Ok(GenerateBumpGloss::Constant(level))
  }
}
