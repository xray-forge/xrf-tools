use clap::{Arg, ArgAction, ArgMatches, Command};
use xrf_cli_core::arguments::{FurtherRootsArgument, InputArgument, JobsArgument};
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_job::parallel::prelude::*;
use xrf_output::OutputOptions;
use xrf_units::format_bytes;
use xrf_vfs::XraySearch;

use crate::link_textures::file_link::FileLink;
use crate::link_textures::texture_link_report::TextureLinkReport;
use crate::link_textures::texture_linker::TextureLinker;
use crate::model_tree::ModelTree;

/// Replaces the pictures that an editor put into glTF files by references to the textures they show.
#[derive(Default)]
pub(crate) struct LinkTexturesCommand;

impl LinkTexturesCommand {
  /// Prints what was done to the file at `place`, and nothing for one that stays as it was.
  fn print_link(output: &OutputOptions, place: &str, link: &FileLink) {
    if let Some(saved) = link.saved {
      xrf_output::info!(
        output,
        "{place}: {} picture(s) replaced, {} smaller",
        link.linked,
        format_bytes(saved)
      );
    }

    if !link.unused.is_empty() {
      xrf_output::info!(
        output,
        "{place}: it does not name these files beside it any more: {}",
        link.unused.join(", ")
      );
    }

    for reason in &link.kept {
      xrf_output::warning!(output, "{place}: {reason}");
    }
  }
}

impl GenericCommand for LinkTexturesCommand {
  fn operation(&self) -> &'static str {
    "link-textures"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to a glTF file (.glb or .gltf), or to a directory of them, in one game data tree")
  }

  fn list_examples(&self) -> &'static [CommandExample] {
    &[
      CommandExample {
        about: "Show what would change in one model",
        line: "xrf-cli model link-textures ./models/models/dynamics/weapons/wpn_ak74/wpn_ak74.glb --dry-run",
      },
      CommandExample {
        about: "Repair every model of a mod that uses textures of the game",
        line: "xrf-cli model link-textures ./mod/models --root ./gamedata",
      },
    ]
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command.about(
      "Replace the pictures that an export put into glTF models or beside them by references to their textures, in \
       place. A picture that was changed is left",
    );
    let command: Command = FurtherRootsArgument::declare(command, "textures").arg(
      Arg::new("dry-run")
        .help("Report what would change without writing")
        .long("dry-run")
        .action(ArgAction::SetTrue),
    );

    JobsArgument::declare(command)
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let is_dry_run: bool = matches.get_flag("dry-run");
    let output: OutputOptions = context.get_output().clone();
    let mut tree: ModelTree = ModelTree::find(InputArgument::of(matches))?;

    // Two workers must not write one file.
    tree.drop_linked_copies()?;

    let search: XraySearch = FurtherRootsArgument::open_search(Some(&tree.root), &FurtherRootsArgument::of(matches))?;
    let linker: TextureLinker<'_> = TextureLinker::new(&tree, &search, is_dry_run);
    let links: Vec<XrfResult<FileLink>> = tree.files.par_iter().map(|it| linker.link(it)).collect();
    let mut report: TextureLinkReport = TextureLinkReport {
      checked: tree.files.len(),
      is_dry_run,
      ..TextureLinkReport::default()
    };

    for (file, link) in tree.files.iter().zip(links) {
      let place: String = file.format_place();

      match link {
        Ok(link) => {
          Self::print_link(&output, &place, &link);
          report.add(&place, link);
        }
        Err(error) => {
          xrf_output::error!(output, "{place}: {error}");
          report.failed.insert(place, error.to_string());
        }
      }
    }

    xrf_output::info!(
      output,
      "{} {} of {} model(s) in {}: {} picture(s) replaced, {} smaller",
      if is_dry_run { "Would change" } else { "Changed" },
      report.changed.len(),
      report.checked,
      format_path(&tree.root),
      report.linked,
      format_bytes(report.changed.values().sum())
    );

    if report.elsewhere > 0 {
      xrf_output::warning!(
        output,
        "{} reference(s) are to textures of another root. The game finds them there, but Blender shows them only when they \
         are under textures/ in the models' own tree",
        report.elsewhere
      );
    }

    // Set before the failure becomes an outcome, so a partly failed run still reports what it wrote.
    context.set_result(|| &report)?;

    if !report.failed.is_empty() {
      return Err(
        XrfError::invalid(format!(
          "{} model(s) were not changed for an error",
          report.failed.len()
        ))
        .into(),
      );
    }

    Ok(())
  }
}
