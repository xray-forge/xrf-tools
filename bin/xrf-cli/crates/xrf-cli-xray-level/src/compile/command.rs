use std::path::{Path, PathBuf};

use clap::builder::PossibleValue;
use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xray_level_compiler::{
  AiMapCovers, AiMapGuid, LevelCompileReport, LevelCompileRequest, LevelCompileStep, LevelCompileStepRun,
  LevelCompiler, LightQuality, RayBackend,
};
use xrf_cli_core::arguments::{InputArgument, JobsArgument};
use xrf_cli_core::bundled_library::BundledLibrary;
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_collections::BTreeSet;
use xrf_error::XrfResult;
use xrf_output::OutputOptions;

/// Compiles a level directory written by `xray-level build` in steps: the geometry, its light (vertices, lightmaps and
/// terrain), the details' light and the AI map.
#[derive(Default)]
pub(crate) struct CompileCommand;

impl GenericCommand for CompileCommand {
  fn operation(&self) -> &'static str {
    "compile"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Path to the level directory, <levels>/<level>, written by `xray-level build`")
  }

  fn list_examples(&self) -> &'static [CommandExample] {
    &[
      CommandExample {
        about: "Compile a built level",
        line: "xrf-cli xray-level compile ./gamedata/levels/zaton",
      },
      CommandExample {
        about: "Compile it again with a quick estimate of the light",
        line: "xrf-cli xray-level compile ./gamedata/levels/zaton --quality draft --force",
      },
    ]
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about(
        "Compile a level directory written by `xray-level build` into the files the game loads. The compile first \
          checks that every input of the chosen steps exists, with a .thm for every texture that build.prj names",
      )
      .arg(
        Arg::new("steps")
          .help("Steps to run, comma-separated. They always run in the order they are listed in. Every step by default")
          .long("steps")
          .value_delimiter(',')
          .value_parser(
            LevelCompileStep::ALL.map(|step| PossibleValue::new(step.get_name()).help(Self::get_step_help(step))),
          ),
      )
      .arg(
        Arg::new("gamedata")
          .help(
            "Game data directory with gamemtl.xr, shaders_xrlc.xr and the textures. By default, the gamedata \
              directory that holds the level's levels directory",
          )
          .long("gamedata")
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("textures")
          .help(
            "Textures root to search for the .thm of every texture that build.prj names, and for the image of each \
              texture with alpha. Each file comes from the first root that has it, and the game data's own textures \
              are searched last. Repeatable",
          )
          .long("textures")
          .action(ArgAction::Append)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("force")
          .help(
            "Overwrite what the steps write (the geometry's files and lightmap pages, level.details, level.ai), and \
              remove the leftover lightmap pages of an earlier compile. Without it, an existing file stops the run \
              before any step. A replaced level.ai keeps its identity while its graph is unchanged, so the level's \
              spawn still loads",
          )
          .short('f')
          .long("force")
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("backend")
          .help("Ray tracing backend of the light, details and ai steps")
          .long("backend")
          .default_value(RayBackend::default().get_name())
          .value_parser(
            RayBackend::ALL.map(|backend| PossibleValue::new(backend.get_name()).help(Self::get_backend_help(backend))),
          ),
      )
      .arg(
        Arg::new("ai-covers")
          .help("Covers computed by the ai step")
          .long("ai-covers")
          .default_value(AiMapCovers::default().get_name())
          .value_parser(
            AiMapCovers::ALL.map(|covers| PossibleValue::new(covers.get_name()).help(Self::get_covers_help(covers))),
          ),
      )
      .arg(
        Arg::new("quality")
          .help("Quality of the light step")
          .long("quality")
          .default_value(LightQuality::default().get_name())
          .value_parser(
            LightQuality::ALL
              .map(|quality| PossibleValue::new(quality.get_name()).help(Self::get_quality_help(quality))),
          ),
      );

    JobsArgument::declare(command)
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let level: PathBuf = InputArgument::of(matches).clone();
    let gamedata: PathBuf = matches
      .get_one::<PathBuf>("gamedata")
      .cloned()
      .unwrap_or_else(|| Self::get_gamedata(&level));
    let request: LevelCompileRequest = LevelCompileRequest {
      steps: matches
        .get_many::<String>("steps")
        .map(|steps| steps.filter_map(|step| LevelCompileStep::from_name(step)).collect())
        .unwrap_or_default(),
      textures: matches
        .get_many::<PathBuf>("textures")
        .map(|roots| roots.cloned().collect())
        .unwrap_or_default(),
      gamedata,
      is_forced: matches.get_flag("force"),
      backend: matches
        .get_one::<String>("backend")
        .and_then(|backend| RayBackend::from_name(backend))
        .unwrap_or_default(),
      dxc: BundledLibrary::find_dxc(),
      gpu: None,
      ai_covers: matches
        .get_one::<String>("ai-covers")
        .and_then(|covers| AiMapCovers::from_name(covers))
        .unwrap_or_default(),
      ai_identity: None,
      light_quality: matches
        .get_one::<String>("quality")
        .and_then(|quality| LightQuality::from_name(quality))
        .unwrap_or_default(),
      level,
    };
    let output: OutputOptions = context.get_output().clone();
    let report: LevelCompileReport = Self::compile(&output, &request)?;

    context.set_result(|| &report)?;

    Ok(())
  }
}

impl CompileCommand {
  /// Returns the `gamedata` directory that holds `levels\<level>`, taken from the level path's parents when it has
  /// them.
  fn get_gamedata(level: &Path) -> PathBuf {
    match level.parent().and_then(Path::parent) {
      Some(gamedata) if !gamedata.as_os_str().is_empty() => gamedata.to_path_buf(),
      _ => level.join("..").join(".."),
    }
  }

  fn get_step_help(step: LevelCompileStep) -> &'static str {
    match step {
      LevelCompileStep::Geometry => {
        "Writes `level`, level.geom, level.geomx and level.cform as xrLC does, and build.cform and build.lights for the \
          later steps"
      }
      LevelCompileStep::Light => {
        "Bakes the light of the vertices, lightmaps and terrain in the same pass as geometry, which it needs. Without \
          it the level gets flat neutral light"
      }
      LevelCompileStep::Details => "Lights build.details into level.details, as xrDO_Light does",
      LevelCompileStep::Ai => "Compiles build.aimap into level.ai, as xrAI -f does, and checks its graph",
    }
  }

  fn get_backend_help(backend: RayBackend) -> &'static str {
    match backend {
      RayBackend::Cpu => "The CPU, which gives the reference result",
      RayBackend::Gpu => {
        "The GPU, which must trace rays: Metal on macOS, elsewhere D3D12 if bin/dxcompiler.dll is beside the CLI, or \
          else Vulkan"
      }
      RayBackend::Auto => "The GPU if it supports ray tracing, or else the CPU",
    }
  }

  fn get_covers_help(covers: AiMapCovers) -> &'static str {
    match covers {
      AiMapCovers::None => {
        "Sets every cover to 0, as xrAI -draft does. Needs no build.cform, so the map can be walked before the geometry \
          is compiled"
      }
      AiMapCovers::Full => "Traces the covers against build.cform, as xrAI -f does",
    }
  }

  fn get_quality_help(quality: LightQuality) -> &'static str {
    match quality {
      LightQuality::Scene => "Uses the sky, sun, lightmap density and samples of build.prj",
      LightQuality::Draft => {
        "A quick estimate. Keeps the sky of build.prj, regenerates the sun at quality 1 (also in build.lights), lights \
          lightmaps at 3 texels a metre with one sample each, and lights each multi-use object, such as a tree, from \
          one sample"
      }
    }
  }

  fn compile(output: &OutputOptions, request: &LevelCompileRequest) -> XrfResult<LevelCompileReport> {
    let report: LevelCompileReport = LevelCompiler::compile(request, &CliJob::for_output(output))?;

    let fallbacks: BTreeSet<&str> = report
      .steps
      .iter()
      .filter_map(|step| step.run.get_traced_on()?.get_fallback())
      .collect();

    for reason in fallbacks {
      xrf_output::warning!(output, "Rays were traced on the CPU, as no GPU could: {reason}");
    }

    for step in &report.steps {
      let run: String = match &step.run {
        LevelCompileStepRun::GeometryCompiler { stats } => format!(
          "{} static visuals of {} triangles, {} trees, {} visuals progressive, {} sectors",
          stats.visuals, stats.triangles, stats.trees, stats.progressive, stats.sectors,
        ),
        LevelCompileStepRun::LightBaker { stats, traced_on } => format!(
          "vertices and trees lit, {} lightmap charts on {} pages, {} textures lit implicitly, traced on {}",
          stats.charts, stats.lightmaps, stats.implicit_maps, traced_on
        ),
        LevelCompileStepRun::DetailLighter { slots, traced_on } => format!(
          "{} slots lit, {} touching no face, {} emptied, {} unplanted, traced on {}",
          slots.lit, slots.untouched, slots.emptied, slots.unplanted, traced_on
        ),
        LevelCompileStepRun::AiMapCompiler {
          covers,
          traced_on,
          guid,
          stats,
          graph,
        } => {
          for finding in graph.checks().iter().flat_map(|check| check.findings()) {
            xrf_output::warning!(output, "{}", finding.message());
          }

          format!(
            "{} nodes, {} covers{}, the identity {}; one-way nodes {}, parts {}",
            stats.nodes,
            covers.get_name(),
            traced_on
              .as_ref()
              .map(|device| format!(" traced on {device}"))
              .unwrap_or_default(),
            match guid {
              AiMapGuid::Kept => "kept",
              AiMapGuid::Derived => "derived",
            },
            stats.one_way_nodes,
            stats.components
          )
        }
      };

      xrf_output::info!(
        output,
        "{}: {run} in {}",
        step.step.get_name(),
        xrf_units::format_duration(step.duration)
      );
    }

    xrf_output::success!(
      output,
      "Compiled {} ({})",
      report.level,
      report
        .steps
        .iter()
        .map(|step| step.step.get_name())
        .collect::<Vec<_>>()
        .join(", ")
    );

    Ok(report)
  }
}
