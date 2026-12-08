use std::path::PathBuf;

use clap::{ArgMatches, Command};
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_fs::format_path;
use xrf_omf::OmfFile;
use xrf_output::OutputOptions;

use super::report::OmfInfoReport;

#[derive(Default)]
pub(crate) struct InfoCommand;

impl GenericCommand for InfoCommand {
  fn operation(&self) -> &'static str {
    "info"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the OMF file")
  }

  fn declare(&self, command: Command) -> Command {
    command.about("Print what an OMF file holds")
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let path: &PathBuf = InputArgument::of(matches);

    let output: OutputOptions = context.get_output().clone();

    xrf_output::info!(output, "Read omf file {}", format_path(path));

    let omf_file: OmfFile = OmfFile::read_from_path(path)?;

    xrf_output::info!(output, "Omf file information");

    xrf_output::info!(output, "Version: {}", omf_file.bank.version);

    let motion_names: Vec<&str> = omf_file.bank.list_motion_names().collect();

    // Names come from the motion definitions; a payload's leading label is not what the engine resolves.
    xrf_output::info!(output, "Motions: {} {}", motion_names.len(), motion_names.join(","));

    let diverging_labels_count: usize = omf_file.bank.count_diverging_labels();

    // Worth saying and not worth printing: release playback ignores the label, and on the banks that have this the
    // stored bytes are not text at all.
    if diverging_labels_count > 0 {
      xrf_output::info!(
        output,
        "Payload labels differing from motion names: {} of {}",
        diverging_labels_count,
        motion_names.len()
      );
    }

    // Keyframe count and playback speed together give effective duration.
    for motion in &omf_file.bank.motions {
      xrf_output::verbose!(
        output,
        "Motion '{}': keyframes {}, flags {:#04b}, speed {}, power {}, accrue {}, falloff {}{}",
        motion.definition.name,
        motion.payload.count,
        motion.definition.flags,
        motion.definition.speed,
        motion.definition.power,
        motion.definition.accrue,
        motion.definition.falloff,
        if motion.has_diverging_label() {
          ", payload label differs"
        } else {
          ""
        }
      );
    }

    xrf_output::info!(output, "Bones total: {}", omf_file.bank.get_bones_count());
    xrf_output::info!(
      output,
      "Parts: {}",
      omf_file
        .bank
        .parts
        .iter()
        .map(|it| it.name.as_str())
        .collect::<Vec<_>>()
        .join(",")
    );

    for part in &omf_file.bank.parts {
      xrf_output::info!(
        output,
        "Part '{}' bones: {}",
        part.name,
        part.list_bone_names().collect::<Vec<&str>>().join(",")
      );
    }

    context.set_result(|| OmfInfoReport::new(&omf_file))?;

    Ok(())
  }
}
