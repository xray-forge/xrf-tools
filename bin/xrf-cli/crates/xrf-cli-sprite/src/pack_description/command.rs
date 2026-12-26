use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::{InputArgument, JobsArgument, LinkPolicyArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_dds::ImageFormat;
use xrf_fs::format_path;
use xrf_output::OutputOptions;
use xrf_sprite::{DescriptionSpriteOptions, DescriptionSpritePacker, DescriptionSpriteResult, SpriteRunPrinter};

use super::report::SpriteDescriptionReport;

#[derive(Default)]
pub(crate) struct PackDescriptionCommand;

impl GenericCommand for PackDescriptionCommand {
  fn operation(&self) -> &'static str {
    "pack-description"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("XML file describing the sheets")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Pack the sprites a texture description xml declares into its sheets")
      .arg(
        Arg::new("base")
          .help("Directory the described sprites are read from")
          .long("base")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("dest")
          .help("Directory the packed sheets are written to, defaults to the base directory")
          .short('d')
          .long("dest")
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("file")
          .help("Name of a described file to pack, repeatable; packs every described file if omitted")
          .long("file")
          .action(ArgAction::Append),
      )
      .arg(
        Arg::new("strict")
          .help("Fail on a sprite that cannot be read instead of leaving its place empty")
          .long("strict")
          .action(ArgAction::SetTrue),
      );

    LinkPolicyArgument::declare(JobsArgument::declare(command))
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let description: &PathBuf = InputArgument::of(matches);

    let base: &PathBuf = matches
      .get_one::<PathBuf>("base")
      .expect("Expected valid base path to be provided");

    let destination: &PathBuf = matches.get_one::<PathBuf>("dest").unwrap_or(base);

    let files: Vec<String> = matches
      .get_many::<String>("file")
      .map(|values| values.cloned().collect())
      .unwrap_or_default();

    let output: OutputOptions = context.get_output().clone();

    xrf_output::info!(
      output,
      "Packing texture descriptions {}, from {} to {}",
      format_path(description),
      format_path(base),
      format_path(destination)
    );

    let options: DescriptionSpriteOptions = DescriptionSpriteOptions {
      listener: SpriteRunPrinter::new_listener(&output),
      job: CliJob::for_output(&output),
      description: description.clone(),
      base: base.clone(),
      output_path: destination.clone(),
      dds_compression_format: ImageFormat::BC3RgbaUnorm,
      files,
      is_strict: matches.get_flag("strict"),
      link_policy: LinkPolicyArgument::of(matches),
      // Only unpacking reads this flag.
      is_forced: false,
    };

    let result: DescriptionSpriteResult = DescriptionSpritePacker::pack_xml_descriptions(&options)?;

    SpriteRunPrinter::print_description_pack(&options, &result, &output);

    xrf_output::success!(
      output,
      "Packed {} sheet(s) with {} sprite(s) in {}",
      result.files,
      result.sprites,
      xrf_units::format_duration(result.duration)
    );

    context.set_result(|| SpriteDescriptionReport::new(&options, &result))
  }
}
