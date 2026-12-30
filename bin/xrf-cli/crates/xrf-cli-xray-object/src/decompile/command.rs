use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xray_object_rawdata::{ObjectDecompileReport, ObjectDecompileRequest, ObjectDecompiler};
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_output::OutputOptions;

/// Decompiles an OGF into the SDK editable object it was exported from, with a provenance sidecar beside it.
#[derive(Default)]
pub(crate) struct DecompileCommand;

impl GenericCommand for DecompileCommand {
  fn operation(&self) -> &'static str {
    "decompile"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the OGF or .dm to decompile")
  }

  fn list_examples(&self) -> &'static [CommandExample] {
    &[CommandExample {
      about: "Decompile a model for the SDK",
      line: "xrf-cli xray-object decompile ./meshes/barrel.ogf --dest ./rawdata/objects/barrel.object",
    }]
  }

  fn declare(&self, command: Command) -> Command {
    command
      .about(
        "Decompile a skeleton or static OGF, or a .dm detail model, into an SDK .object with a .object.xrf.json \
          provenance sidecar",
      )
      .arg(
        Arg::new("dest")
          .help("Path of the .object to write. Its sidecar is written beside it")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("force")
          .help("Overwrite an existing .object and sidecar")
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      )
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let request: ObjectDecompileRequest = ObjectDecompileRequest {
      source: InputArgument::of(matches).clone(),
      destination: matches
        .get_one::<PathBuf>("dest")
        .expect("the destination is required")
        .clone(),
      is_forced: matches.get_flag("force"),
    };
    let output: OutputOptions = context.get_output().clone();
    let report: ObjectDecompileReport = ObjectDecompiler::decompile_to_path(&request)?;

    Self::print(&output, &report);
    context.set_result(|| &report)?;

    Ok(())
  }
}

impl DecompileCommand {
  fn print(output: &OutputOptions, report: &ObjectDecompileReport) {
    xrf_output::success!(
      output,
      "Decompiled {} into {}: {} surfaces, {} points, {} faces ({} two-sided), {} bones; provenance in {}",
      report.source,
      report.destination,
      report.surfaces,
      report.points,
      report.faces,
      report.two_sided_faces,
      report.bones,
      report.sidecar
    );
  }
}
