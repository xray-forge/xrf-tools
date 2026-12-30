use std::path::PathBuf;

use clap::builder::PossibleValue;
use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xray_object_rawdata::{ObjectCompileReport, ObjectCompileRequest, ObjectCompiler, TangentMethod};
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_output::OutputOptions;

/// Compiles an SDK editable object into the OGF the engine loads, as the Actor Editor's export does, or into a detail
/// model as the Level Editor's `EDetail` exports one.
#[derive(Default)]
pub(crate) struct CompileCommand;

impl GenericCommand for CompileCommand {
  fn operation(&self) -> &'static str {
    "compile"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the .object to compile")
  }

  fn list_examples(&self) -> &'static [CommandExample] {
    &[CommandExample {
      about: "Compile an SDK object into a model",
      line: "xrf-cli xray-object compile ./rawdata/objects/barrel.object --dest ./meshes/barrel.ogf",
    }]
  }

  fn declare(&self, command: Command) -> Command {
    command
      .about(
        "Compile an SDK .object into the OGF the engine loads, a skeleton if it has bones and a static visual \
          otherwise, or into a .dm detail model if the destination is one",
      )
      .arg(
        Arg::new("dest")
          .help(
            "Path of the OGF or .dm to write. The flags and scale range of a .dm come from the sidecar of an object \
              decompiled from one, or else are the editor's defaults",
          )
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("force")
          .help("Overwrite an existing OGF")
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("tangents")
          .help("Tangent method of a skeleton. A static visual stores no tangents")
          .long("tangents")
          .value_parser([
            PossibleValue::new(Self::AUTO).help(
              "The method named in a decompiled object's provenance sidecar (MikkTSpace for a model exported from \
                Blender), or else the Actor Editor's",
            ),
            PossibleValue::new(Self::ACTOR_EDITOR).help("The Actor Editor's method"),
            PossibleValue::new(Self::MIKKTSPACE).help("MikkTSpace"),
          ])
          .default_value(Self::AUTO),
      )
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let request: ObjectCompileRequest = ObjectCompileRequest {
      source: InputArgument::of(matches).clone(),
      destination: matches
        .get_one::<PathBuf>("dest")
        .expect("the destination is required")
        .clone(),
      tangents: Self::get_tangents(
        matches
          .get_one::<String>("tangents")
          .map(String::as_str)
          .expect("the tangent method has a default"),
      ),
      is_forced: matches.get_flag("force"),
    };
    let output: OutputOptions = context.get_output().clone();
    let report: ObjectCompileReport = ObjectCompiler::compile_to_path(&request)?;

    Self::print(&output, &report);
    context.set_result(|| &report)?;

    Ok(())
  }
}

impl CompileCommand {
  const AUTO: &'static str = "auto";
  const ACTOR_EDITOR: &'static str = "actor-editor";
  const MIKKTSPACE: &'static str = "mikktspace";

  /// Returns the tangent method named by `tangents`, or `None` for `auto`, which follows the object's provenance
  /// sidecar.
  fn get_tangents(tangents: &str) -> Option<TangentMethod> {
    match tangents {
      Self::ACTOR_EDITOR => Some(TangentMethod::ActorEditor),
      Self::MIKKTSPACE => Some(TangentMethod::MikkTSpace),
      // Only `auto`, the default, is left.
      _ => None,
    }
  }

  fn print(output: &OutputOptions, report: &ObjectCompileReport) {
    xrf_output::success!(
      output,
      "Compiled {} into {}: {} children, {} vertices, {} faces ({} dropped), {} bones, {}",
      report.source,
      report.destination,
      report.children,
      report.vertices,
      report.faces,
      report.dropped_faces,
      report.bones,
      match report.tangents {
        Some(TangentMethod::ActorEditor) => "Actor Editor tangents",
        Some(TangentMethod::MikkTSpace) => "MikkTSpace tangents",
        None => "no tangents",
      }
    );
  }
}
