use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xray_level_rawdata::{
  LevelBuildExporter, LevelBuildImpostorLimit, LevelBuildReport, LevelBuildRequest, LevelExportedPrevious,
};
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_output::OutputOptions;

/// Builds a Level Editor scene's game files into a level directory, as the editor's Build writes them.
#[derive(Default)]
pub(crate) struct BuildCommand;

impl GenericCommand for BuildCommand {
  fn operation(&self) -> &'static str {
    "build"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the scene's .level. Its parts are read from the directory of the same name beside it")
  }

  fn list_examples(&self) -> &'static [CommandExample] {
    &[CommandExample {
      about: "Build a scene with everything its compile needs",
      line: "xrf-cli xray-level build ./rawdata/levels/zaton.level --dest ./gamedata/levels/zaton --game-materials ./gamedata/gamemtl.xr",
    }]
  }

  fn declare(&self, command: Command) -> Command {
    command
      .about(
        "Build an SDK Level Editor scene into a level directory, as the editor's Build does. It writes level.game, \
          level.env_mod and level.fog_vol, and, where the scene has the parts, level.spawn, level_rs.spawn, \
          level.ps_static, level.snd_static, level.snd_env and level.wallmarks. With --game-materials it also writes \
          the files `xray-level compile` reads: build.prj with the scene's build options, level.ltx, level.hom and \
          level.som for occluding objects, build.details and build_details.dds for details, build.aimap for an AI \
          map, level_lods.dds and level_lods_nm.dds for impostors of multi-use objects, and meshes/brkbl#<n>.ogf for \
          each breakable part",
      )
      .arg(
        Arg::new("dest")
          .help("Level directory to write the files into")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("objects")
          .help(
            "Objects root ($objects$) to read the scene's objects from. Each object comes from the first root that \
              has it. By default, the objects directory beside the scene's levels directory, where \
              `xray-level decompile` writes them. Repeatable. Needs --game-materials",
          )
          .long("objects")
          .action(ArgAction::Append)
          .requires("game-materials")
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("textures")
          .help(
            "Textures root ($game_textures$) with the textures of detail objects, merged into build_details.dds, and \
              the impostor strips of multi-use objects (lod/lod_<object>.dds and _nm), merged into level_lods.dds and \
              level_lods_nm.dds. By default, gamedata/textures beside the scene's rawdata directory, where \
              `xray-level decompile` writes them. The breakables' engine shaders are checked against shaders.xr of the \
              same gamedata, if it exists. Needs --game-materials",
          )
          .long("textures")
          .requires("game-materials")
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("game-materials")
          .help(
            "Game material library, gamemtl.xr, with the materials the objects' surfaces name. Needed to write \
              build.prj, level.ltx and the occluders",
          )
          .long("game-materials")
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("sdk-impostor-atlas")
          .help(
            "Keep the impostor atlas within the 2048 by 2048 of SDK 0.7, and refuse a level of more than 128 \
              impostors as that Level Editor does. By default the atlas grows to 4096 a side, as in the largest \
              levels of the extended tree",
          )
          .long("sdk-impostor-atlas")
          .requires("game-materials")
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("force")
          .help(
            "Overwrite existing files, and remove those that an earlier build wrote and this one does not. Without \
              it, an existing file stops the run before the scene is read",
          )
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      )
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let request: LevelBuildRequest = LevelBuildRequest {
      source: InputArgument::of(matches).clone(),
      destination: matches
        .get_one::<PathBuf>("dest")
        .expect("the destination is required")
        .clone(),
      objects: matches
        .get_many::<PathBuf>("objects")
        .map(|roots| roots.cloned().collect())
        .unwrap_or_default(),
      game_materials: matches.get_one::<PathBuf>("game-materials").cloned(),
      textures: matches.get_one::<PathBuf>("textures").cloned(),
      impostor_limit: if matches.get_flag("sdk-impostor-atlas") {
        LevelBuildImpostorLimit::Sdk
      } else {
        LevelBuildImpostorLimit::Extended
      },
      is_forced: matches.get_flag("force"),
    };
    let report: LevelBuildReport =
      LevelBuildExporter::build_to_directory(&request, &CliJob::for_output(context.get_output()))?;

    Self::print(context.get_output(), &report);
    context.set_result(|| &report)?;

    Ok(())
  }
}

impl BuildCommand {
  /// Prints the written files with what they replaced, the removed files and the refused parts.
  fn print(output: &OutputOptions, report: &LevelBuildReport) {
    for finding in &report.findings {
      xrf_output::warning!(output, "{}: {}", finding.object, finding.reason);
    }

    if !report.removed.is_empty() {
      xrf_output::info!(
        output,
        "Removed what an earlier build wrote and this one does not: {}",
        report.removed.join(", ")
      );
    }

    xrf_output::success!(
      output,
      "Built {} into {}: {}",
      report.source,
      report.destination,
      report
        .files
        .iter()
        .map(|file| format!(
          "{} ({})",
          file.name,
          match file.previous {
            LevelExportedPrevious::New => "new",
            LevelExportedPrevious::Same => "same",
            LevelExportedPrevious::Changed => "changed",
          }
        ))
        .collect::<Vec<_>>()
        .join(", ")
    );
  }
}
