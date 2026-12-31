use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::{InputArgument, JobsArgument};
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
use crate::model_search::ModelSearch;
use crate::model_tree::ModelTree;

/// Replaces the pictures that an editor put into glTF files by references to the textures they show.
#[derive(Default)]
pub(crate) struct LinkTexturesCommand;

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
    let command: Command = command
      .about(
        "Replace the pictures that an export put into glTF models or beside them by references to their textures, in \
         place. A picture that was changed is left",
      )
      .arg(
        Arg::new("root")
          .help("Root to search for textures, after the input's own tree. Repeatable")
          .long("root")
          .action(ArgAction::Append)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("dry-run")
          .help("Report what would change without writing")
          .long("dry-run")
          .action(ArgAction::SetTrue),
      );

    JobsArgument::declare(command)
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let is_dry_run: bool = matches.get_flag("dry-run");
    let roots: Vec<PathBuf> = matches
      .get_many::<PathBuf>("root")
      .map(|values| values.cloned().collect())
      .unwrap_or_default();
    let output: OutputOptions = context.get_output().clone();
    let tree: ModelTree = ModelTree::find(InputArgument::of(matches))?;
    let search: XraySearch = ModelSearch::open(Some(&tree.root), &roots)?;
    let linker: TextureLinker<'_> = TextureLinker {
      root: &tree.root,
      search: &search,
      is_dry_run,
    };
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
          report.linked += link.linked;
          report.elsewhere += link.elsewhere;

          if let Some(saved) = link.saved {
            xrf_output::info!(
              output,
              "{place}: {} picture(s) replaced, {} smaller",
              link.linked,
              format_bytes(saved)
            );
            report.changed.insert(place.clone(), saved);
          }

          if !link.unused.is_empty() {
            xrf_output::info!(
              output,
              "{place}: it does not name these files beside it any more: {}",
              link.unused.join(", ")
            );
            report.unused.insert(place.clone(), link.unused);
          }

          if !link.kept.is_empty() {
            for reason in &link.kept {
              xrf_output::warning!(output, "{place}: {reason}");
            }

            report.kept.insert(place, link.kept);
          }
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
