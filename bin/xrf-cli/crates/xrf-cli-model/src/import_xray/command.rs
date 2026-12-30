use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::{InputArgument, JobsArgument};
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_error::XrfError;
use xrf_fs::format_path;
use xrf_output::OutputOptions;

use crate::import_xray::model_import_report::ModelImportReport;
use crate::import_xray::model_tree_import::ModelTreeImport;

/// Turns X-Ray models into glTF ones, with the textures they name.
#[derive(Default)]
pub(crate) struct ImportXrayCommand;

impl GenericCommand for ImportXrayCommand {
  fn operation(&self) -> &'static str {
    "import-xray"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to an OGF file, or to a directory of them, in one game data tree")
  }

  fn list_examples(&self) -> &'static [CommandExample] {
    &[
      CommandExample {
        about: "Import one weapon to edit in Blender",
        line: "xrf-cli model import-xray ./gamedata/meshes/dynamics/weapons/wpn_ak74/wpn_ak74.ogf --dest ./models",
      },
      CommandExample {
        about: "Import every model of a mod that uses the textures of the game",
        line: "xrf-cli model import-xray ./mod/meshes --dest ./models --root ./gamedata",
      },
    ]
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Turn X-Ray models (.ogf) into glTF models (.glb) that Blender opens, with the textures they name")
      .arg(
        Arg::new("dest")
          .help(
            "Directory to write to. A model goes under meshes/ and its textures under textures/, as in its own tree",
          )
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("root")
          .help("Root to search for textures after the models' own tree. Repeatable")
          .long("root")
          .action(ArgAction::Append)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("force")
          .help("Replace models and textures that are already at the destination")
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
    let output: OutputOptions = context.get_output().clone();
    let report: ModelImportReport = ModelTreeImport {
      destination,
      roots: &roots,
      is_forced: matches.get_flag("force"),
    }
    .import(InputArgument::of(matches))?;

    for finding in &report.findings {
      xrf_output::error!(output, "{}: {}", finding.source, finding.message);
    }

    for (model, vertices) in &report.repaired {
      xrf_output::warning!(
        output,
        "{model}: texture coordinates of {vertices} vertices were not numbers and are now zero"
      );
    }

    for (model, bones) in &report.skipped_shapes {
      xrf_output::warning!(
        output,
        "{model}: hit shapes left out, as their kind is unknown or their numbers describe no shape: {}",
        bones.join(", ")
      );
    }

    for texture in &report.missing_textures {
      xrf_output::warning!(output, "Texture not found: {texture}");
    }

    xrf_output::info!(
      output,
      "Imported {} of {} model(s) into {}: {} vertices, {} triangles, {} hit shape(s), {} texture(s), {} not found",
      report.imported,
      report.checked,
      format_path(destination),
      report.vertices,
      report.triangles,
      report.shapes,
      report.textures,
      report.missing_textures.len()
    );

    // Set before the failure becomes an outcome, so a partly failed run still reports what it wrote.
    context.set_result(|| &report)?;

    if !report.findings.is_empty() {
      return Err(
        XrfError::invalid(format!(
          "The import met {} error(s), and imported {} of {} model(s)",
          report.findings.len(),
          report.imported,
          report.checked
        ))
        .into(),
      );
    }

    Ok(())
  }
}
