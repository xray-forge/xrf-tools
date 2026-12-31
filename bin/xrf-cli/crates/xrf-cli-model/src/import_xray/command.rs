use std::path::PathBuf;

use clap::builder::PossibleValuesParser;
use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::{InputArgument, JobsArgument};
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_error::XrfError;
use xrf_gltf::GltfFormat;
use xrf_model_xray_import::ModelImportReport;
use xrf_output::OutputOptions;

use crate::import_xray::host_model_import::HostModelImport;

/// Turns X-Ray models and motion banks into glTF files with their definitions, and the textures they name.
#[derive(Default)]
pub(crate) struct ImportXrayCommand;

impl GenericCommand for ImportXrayCommand {
  fn operation(&self) -> &'static str {
    "import-xray"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to an OGF or OMF file, or to a directory of them, in one game data tree")
  }

  fn list_examples(&self) -> &'static [CommandExample] {
    &[
      CommandExample {
        about: "Import one weapon to edit in Blender",
        line: "xrf-cli model import-xray ./gamedata/meshes/dynamics/weapons/wpn_ak74/wpn_ak74.ogf --dest ./models",
      },
      CommandExample {
        about: "Import the motions that all stalkers share",
        line: "xrf-cli model import-xray ./gamedata/meshes/actors/stalker_animation.omf --dest ./models",
      },
      CommandExample {
        about: "Import every model of a mod that uses the textures of the game",
        line: "xrf-cli model import-xray ./mod/meshes --dest ./models --root ./gamedata",
      },
    ]
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about(
        "Turn X-Ray models (.ogf) and motion banks (.omf) into glTF files for Blender, with their textures and an \
         .ltx file each for physics and clips",
      )
      .arg(
        Arg::new("dest")
          .help(
            "Directory to write to. A model goes under models/, its textures under textures/ and its .ltx files under \
             definitions/models/",
          )
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("root")
          .help("Root to search for textures, motion banks and skeletons, after the input's own tree. Repeatable")
          .long("root")
          .action(ArgAction::Append)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("format")
          .help("Form to write: glb for one file, or gltf for a text with its arrays in a .bin file beside it")
          .long("format")
          .default_value(GltfFormat::default().get_extension())
          .value_parser(PossibleValuesParser::new(
            GltfFormat::ALL.map(GltfFormat::get_extension),
          )),
      )
      .arg(
        Arg::new("force")
          .help("Replace files that are already at the destination")
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      );

    JobsArgument::declare(command)
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let destination: &PathBuf = matches.get_one::<PathBuf>("dest").expect("the destination is required");
    let roots: Vec<PathBuf> = matches
      .get_many::<PathBuf>("root")
      .map(|values| values.cloned().collect())
      .unwrap_or_default();
    let name: &String = matches.get_one::<String>("format").expect("the format has a default");
    let format: GltfFormat = GltfFormat::ALL
      .into_iter()
      .find(|it| it.get_extension() == name)
      .expect("the parser takes only the formats");
    let output: OutputOptions = context.get_output().clone();
    let report: ModelImportReport = HostModelImport {
      destination,
      roots: &roots,
      format,
      is_forced: matches.get_flag("force"),
    }
    .import(InputArgument::of(matches))?;

    for finding in &report.findings {
      xrf_output::error!(output, "{finding}");
    }

    for warning in report.list_warnings() {
      xrf_output::warning!(output, "{warning}");
    }

    for result in report.list_results(destination) {
      xrf_output::info!(output, "{result}");
    }

    // Set before the failure becomes an outcome, so a partly failed run still reports what it wrote.
    context.set_result(|| &report)?;

    if !report.findings.is_empty() {
      return Err(
        XrfError::invalid(format!(
          "The import met {} error(s), and imported {} of {} model(s) and {} of {} motion bank(s)",
          report.findings.len(),
          report.imported,
          report.checked,
          report.imported_banks,
          report.checked_banks
        ))
        .into(),
      );
    }

    Ok(())
  }
}
