use std::path::PathBuf;

use clap::builder::PossibleValue;
use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xray_level_rawdata::{LevelDecompileReport, LevelDecompileRequest, LevelSceneDecompiler, LevelSurfaces};
use xrf_cli_core::arguments::{InputArgument, JobsArgument, LinkPolicyArgument};
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_collections::BTreeMap;
use xrf_output::OutputOptions;

/// Decompiles a compiled level's directory into a Level Editor scene, with a provenance sidecar beside it.
#[derive(Default)]
pub(crate) struct DecompileCommand;

impl GenericCommand for DecompileCommand {
  fn operation(&self) -> &'static str {
    "decompile"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path(
      "Path to the level's directory, with level, build.lights, level.game, level.ps_static and the rest",
    )
  }

  fn list_examples(&self) -> &'static [CommandExample] {
    &[CommandExample {
      about: "Decompile a level into a Level Editor scene",
      line: "xrf-cli xray-level decompile ./gamedata/levels/zaton --dest ./rawdata/levels/zaton.level",
    }]
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about(
        "Decompile a compiled level into an SDK Level Editor scene (.level and its parts), with a .level.xrf.json \
          provenance sidecar. The scene has the parts the build passes through (particles, sounds, sound \
          environments, fog volumes, wall marks, patrol paths, respawn points, environment modifiers and entity \
          spawns), the level's glows and lights, its sectors and portals, its grass, and its static geometry as one \
          .object per sector",
      )
      .arg(
        Arg::new("dest")
          .help(
            "Path of the .level to write, which also names the level. Its parts go into the directory of the same \
              name beside it, and its sidecar beside it",
          )
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("objects")
          .help(
            "Objects root ($objects$) to write the scene's .object files into, under levels/<level>/. By default, the \
              objects directory beside the destination's directory, as the SDK lays out rawdata/levels and \
              rawdata/objects",
          )
          .long("objects")
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("textures")
          .help(
            "Game textures root ($game_textures$) to write the textures the build and compile need into: the impostor \
              strips of tree models under lod/, the grass textures under det/ and the terrain image under terrain/. \
              A texture of the game or the library that is already there is kept, also with --force. By default, \
              gamedata/textures beside the destination's rawdata directory, as the SDK lays out editors/rawdata and \
              editors/gamedata",
          )
          .long("textures")
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("surfaces")
          .help("Materials and compiler shaders of the geometry's surfaces")
          .long("surfaces")
          .value_parser([
            PossibleValue::new("infer").help(
              "Takes each game material from the collision face beneath, and picks a compiler shader that fits what \
                the level shows",
            ),
            PossibleValue::new("defaults").help("Gives every surface the editor's own"),
          ])
          .default_value("infer"),
      )
      .arg(
        Arg::new("game-materials")
          .help(
            "Game material library that names the collision materials. gamemtl.xr of the level's gamedata by \
            default",
          )
          .long("game-materials")
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("compiler-shaders")
          .help(
            "Compiler shader library to infer compiler shaders from. shaders_xrlc.xr of the level's gamedata by \
              default",
          )
          .long("compiler-shaders")
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("library")
          .help(
            "Object library root, such as an SDK's rawdata/objects. Its objects found in the static geometry, and its \
              trees found as tree models, are placed by reference and copied beside the scene's objects. The level's \
              grass models are looked up in it, and come back as objects of the level where it lacks them. The \
              shader pairs of its surfaces decide between compiler shaders that fit equally. Repeatable",
          )
          .long("library")
          .action(ArgAction::Append)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("spawn")
          .help(
            "Name of the game spawn, spawns/<spawn>.spawn beside the level's levels directory, whose objects on the \
              level replace the entities of level.spawn. all.spawn by default, if it exists",
          )
          .long("spawn")
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("force")
          .help(
            "Overwrite an existing .level with its parts, sidecar, objects and textures, and remove the level's parts \
              and objects that an earlier decompile wrote and this one does not. Without it, an existing scene or \
              object stops the run before the level is read",
          )
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      );

    JobsArgument::declare(LinkPolicyArgument::declare(command))
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let request: LevelDecompileRequest = LevelDecompileRequest {
      source: InputArgument::of(matches).clone(),
      destination: matches
        .get_one::<PathBuf>("dest")
        .expect("the destination is required")
        .clone(),
      objects: matches.get_one::<PathBuf>("objects").cloned(),
      textures: matches.get_one::<PathBuf>("textures").cloned(),
      game_spawn: matches.get_one::<String>("spawn").cloned(),
      surfaces: match matches.get_one::<String>("surfaces").map(String::as_str) {
        Some("defaults") => LevelSurfaces::Defaults,
        _ => LevelSurfaces::Infer,
      },
      game_materials: matches.get_one::<PathBuf>("game-materials").cloned(),
      compiler_shaders: matches.get_one::<PathBuf>("compiler-shaders").cloned(),
      libraries: matches
        .get_many::<PathBuf>("library")
        .map(|roots| roots.cloned().collect())
        .unwrap_or_default(),
      is_forced: matches.get_flag("force"),
      link_policy: LinkPolicyArgument::of(matches),
    };
    let report: LevelDecompileReport =
      LevelSceneDecompiler::decompile_to_path(&request, &CliJob::for_output(context.get_output()))?;

    Self::print(context.get_output(), &report);
    context.set_result(|| &report)?;

    Ok(())
  }
}

impl DecompileCommand {
  /// Prints the written files by kind, the removed files, and warnings about inferred or omitted parts.
  fn print(output: &OutputOptions, report: &LevelDecompileReport) {
    if !report.removed.is_empty() {
      xrf_output::info!(
        output,
        "Removed what an earlier decompile wrote and this one does not: {}",
        report.removed.join(", ")
      );
    }

    if let Some(surfaces) = report.geometry.as_ref().and_then(|geometry| geometry.surfaces.as_ref()) {
      xrf_output::info!(
        output,
        "Surfaces: game materials from {} triangles on a collision face and {} traced to one, {} on none; {} compiler \
         shaders chosen, each with its reason in the sidecar",
        surfaces.exact_triangles,
        surfaces.traced_triangles,
        surfaces.uncollided_triangles,
        surfaces.compiler_shaders
      );

      if surfaces.unknown_game_materials > 0 {
        xrf_output::warning!(
          output,
          "{} collision materials are not in the game material library; their surfaces take default",
          surfaces.unknown_game_materials
        );
      }
    }

    if let Some(geometry) = &report.geometry {
      xrf_output::info!(
        output,
        "Static geometry: {} objects under {}, {} faces from {} triangles ({} two-sided folds, {} repeats dropped); \
         {} tree placements of {} tree models, {} of them library trees, {} with impostor strips under {}; {} \
         collision faces no render triangle draws",
        geometry.objects,
        report.objects_root,
        geometry.stats.faces,
        geometry.stats.static_triangles,
        geometry.stats.two_sided_faces,
        geometry.stats.repeated_triangles,
        geometry.stats.tree_placements,
        geometry.stats.library_tree_models + geometry.stats.tree_models,
        geometry.stats.library_tree_models,
        geometry.stats.tree_impostors,
        report.textures_root,
        geometry.stats.collision_only_faces
      );

      if geometry.stats.instances + geometry.stats.library_tree_models > 0 {
        xrf_output::info!(
          output,
          "Library objects: {} placements of {} objects found in the static geometry, taking {} of its triangles; {} \
           tree models found to be library trees; each copied beside the objects, as the sidecar records",
          geometry.stats.instances,
          geometry.stats.instance_objects,
          geometry.stats.instance_triangles,
          geometry.stats.library_tree_models
        );
      }
    }

    if let Some(root) = report.game_spawn.as_ref().filter(|root| root.objects > 0) {
      xrf_output::info!(
        output,
        "Entities from {} ({} objects): {} disagreements with level.spawn and {} update packets recorded in the sidecar",
        root.file,
        root.objects,
        root.disagreements,
        root.update_packets
      );
    }

    if report.textures > 0 {
      xrf_output::info!(
        output,
        "Textures: {} that a build and compile of the scene need, under {}; those of the game or the library already \
         there are kept",
        report.textures,
        report.textures_root
      );
    }

    if !report.findings.is_empty() {
      let mut counts: BTreeMap<&str, usize> = BTreeMap::new();

      for finding in &report.findings {
        *counts.entry(&finding.file).or_default() += 1;
      }

      xrf_output::warning!(
        output,
        "Left out, or kept another way, as the scene cannot hold it: {}. The sidecar names each with its reason",
        counts
          .iter()
          .map(|(file, count)| format!("{count} of {file}"))
          .collect::<Vec<_>>()
          .join(", ")
      );
    }

    xrf_output::success!(
      output,
      "Decompiled {} into {} from {} files: {}; provenance in {}",
      report.source,
      report.destination,
      report.sources.len(),
      report
        .tools
        .iter()
        .map(|tool| match tool.objects {
          Some(objects) => format!("{} {objects}", tool.name),
          None => tool.name.clone(),
        })
        .collect::<Vec<_>>()
        .join(", "),
      report.sidecar
    );
  }
}
