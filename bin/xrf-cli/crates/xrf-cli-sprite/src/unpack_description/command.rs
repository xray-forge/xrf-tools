use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::{InputArgument, JobsArgument, LinkPolicyArgument};
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_dds::ImageFormat;
use xrf_fs::format_path;
use xrf_output::OutputOptions;
use xrf_sprite::{DescriptionSpriteOptions, DescriptionSpriteResult, DescriptionSpriteUnpacker, SpriteRunPrinter};

use crate::pack_description::report::SpriteDescriptionReport;

#[derive(Default)]
pub(crate) struct UnpackDescriptionCommand;

impl GenericCommand for UnpackDescriptionCommand {
  fn operation(&self) -> &'static str {
    "unpack-description"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the XML file that describes the sheets")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Unpack the sprites that a texture description XML declares from its sheets")
      .arg(
        Arg::new("base")
          .help("Directory to read the sheets from")
          .long("base")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("dest")
          .help("Directory to write the sprites into. The base directory by default")
          .short('d')
          .long("dest")
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("file")
          .help("Name of a described file to unpack. Every described file by default. Repeatable")
          .long("file")
          .action(ArgAction::Append),
      )
      .arg(
        Arg::new("strict")
          .help("Fail if a sheet cannot be read or a sprite lies outside its sheet, instead of skipping it")
          .long("strict")
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("force")
          .help(
            "Overwrite sprites that already exist in the destination, matching their names in any case. Without it, \
              an existing sprite stops the run before anything is written",
          )
          .short('f')
          .long("force")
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
      "Unpacking texture descriptions {}, from {} to {}",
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
      is_forced: matches.get_flag("force"),
    };

    let result: DescriptionSpriteResult = DescriptionSpriteUnpacker::unpack_xml_descriptions(&options)?;

    SpriteRunPrinter::print_description_unpack(&options, &result, &output);

    xrf_output::success!(
      output,
      "Unpacked {} sprite(s) from {} sheet(s) in {}",
      result.sprites,
      result.files,
      xrf_units::format_duration(result.duration)
    );

    context.set_result(|| SpriteDescriptionReport::new(&options, &result))
  }
}
