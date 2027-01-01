use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use clap::{Arg, ArgAction, ArgMatches, Command};
use xrf_cli_core::arguments::{
  EngineTargetArgument, InputArgument, JobsArgument, LtxDialectArgument, XrayRootsArguments,
};
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{WrittenFiles, format_path};
use xrf_job::ExecutionRequest;
use xrf_level_map_renderer::{LevelMapLook, LevelMapTree};
use xrf_level_source::LevelConfigs;
use xrf_output::OutputOptions;
use xrf_vfs::{XrayMountMode, XrayRoots, XraySearch, XrayVfsHost};

use crate::arguments::{
  LevelMapAnnotationArguments, LevelMapLookArguments, LevelMapOutputArguments, LevelMapRequestArguments,
  LevelSelectionArguments,
};
use crate::level_map_rendering::LevelMapRendering;
use crate::render_map::failed_level_map::FailedLevelMap;
use crate::render_map::level_map_report::LevelMapReport;
use crate::render_map::level_map_run::LevelMapRun;
use crate::render_map::level_map_target::LevelMapTarget;
use crate::render_map::report::LevelRenderMapReport;

#[derive(Default)]
pub(crate) struct RenderMapCommand;

impl GenericCommand for RenderMapCommand {
  fn operation(&self) -> &'static str {
    "render-map"
  }

  fn input(&self) -> CommandInput {
    CommandInput::paths("Gamedata directory or installation that has the levels. Repeat to layer roots")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = LevelSelectionArguments::declare(
      command.about("Draw maps of levels from above, transparent where a level has nothing"),
    );
    let command: Command = LevelMapAnnotationArguments::declare(LevelMapLookArguments::declare(
      LevelMapRequestArguments::declare(LevelMapOutputArguments::declare(command)),
    ))
    .arg(
      Arg::new("dry-run")
        .help("Print the size and the files of each map without drawing it")
        .long("dry-run")
        .action(ArgAction::SetTrue),
    )
    .arg(
      Arg::new("force")
        .help("Overwrite existing maps and annotations")
        .short('f')
        .long("force")
        .action(ArgAction::SetTrue),
    );

    JobsArgument::declare(EngineTargetArgument::declare(LtxDialectArgument::declare(
      XrayRootsArguments::declare_source(command, XrayMountMode::ContainingInstallation),
    )))
  }

  fn list_examples(&self) -> &'static [CommandExample] {
    &[
      CommandExample {
        about: "Draw a level at the size of the game's own maps",
        line: "xrf-cli level render-map ./gamedata --source directory --level zaton --dest ./maps",
      },
      CommandExample {
        about: "Draw a part of it at twice the size, with the objects that stand there",
        line: "xrf-cli level render-map ./gamedata --source directory --level zaton --dest ./maps --size 4096 \
               --rect -100,-100,200,200 --show props",
      },
      CommandExample {
        about: "Mark its smart terrains and the ways to other levels, in an SVG beside the map",
        line: "xrf-cli level render-map ./gamedata --source directory --level zaton --dest ./maps \
               --annotate smart-terrains --annotate level-changers",
      },
      CommandExample {
        about: "Draw every level again as a texture, all at one scale",
        line: "xrf-cli level render-map ./gamedata --source directory --all-levels --dest ./maps --force --format dds \
               --pixels-per-metre 1.5",
      },
    ]
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let started_at: Instant = Instant::now();
    let output: OutputOptions = context.get_output().clone();

    LevelMapRequestArguments::check(matches)?;

    let roots: XrayRoots = XrayRoots::from_paths(
      InputArgument::list_of(matches).into_iter().cloned(),
      XrayRootsArguments::source_of(matches)?,
    );
    let vfs: Arc<XrayVfsHost> = Arc::new(XrayVfsHost::default());
    let search: XraySearch = vfs.search(&roots)?;
    let targets: Vec<LevelMapTarget> = LevelSelectionArguments::select(matches, &search, &output)?
      .into_iter()
      .map(|level| LevelMapTarget::read(matches, level, &search))
      .collect::<XrfResult<_>>()?;
    let directory: &Path = LevelMapOutputArguments::get_directory(matches);

    LevelMapTarget::require_own_files(&targets)?;

    if directory.is_file() {
      return Err(XrfError::invalid(format!("{} is a file, not a directory", format_path(directory))).into());
    }

    let is_dry_run: bool = matches.get_flag("dry-run");
    let written: WrittenFiles =
      WrittenFiles::new(directory).with_files(targets.iter().flat_map(|target| target.files.list_names()));

    written.ensure_free(matches.get_flag("force"))?;

    // Found here, since a map is written only after its level is drawn.
    if !is_dry_run {
      written.ensure_writable()?;
    }

    let look: LevelMapLook = LevelMapLookArguments::of(matches);
    let rendering: Option<LevelMapRendering> = if is_dry_run {
      None
    } else {
      let workers: ExecutionRequest = JobsArgument::of(matches).unwrap_or(ExecutionRequest::Auto);

      Some(LevelMapRendering::start(&search, workers, look.clone())?)
    };
    let mut run: LevelMapRun<'_> = LevelMapRun {
      matches,
      output: &output,
      tree: LevelMapTree {
        vfs,
        configs: LevelConfigs {
          roots,
          dialect: LtxDialectArgument::of(matches),
        },
        engine: EngineTargetArgument::of(matches),
      },
      look: &look,
      rendering,
    };
    let mut maps: Vec<LevelMapReport> = Vec::new();
    let mut failures: Vec<FailedLevelMap> = Vec::new();

    for target in &targets {
      match run.draw(target) {
        Ok(map) => maps.push(map),
        Err(error) => {
          // A renderer failure is not the level's fault and would fail every later level too.
          let is_fatal: bool = matches!(error, XrfError::Internal { .. });

          // The error of the only level ends the command, which prints it.
          if targets.len() > 1 {
            xrf_output::failure!(output, "No map of {}: {error}", target.level);
          }

          failures.push(FailedLevelMap {
            level: target.level.clone(),
            error,
          });

          if is_fatal {
            break;
          }
        }
      }
    }

    let drawn: usize = maps.len();

    context.set_result(|| LevelRenderMapReport {
      is_dry_run,
      maps: &maps,
      failed: &failures,
    })?;

    if targets.len() == 1
      && let Some(FailedLevelMap { error, .. }) = failures.pop()
    {
      return Err(error.into());
    }

    if !failures.is_empty() {
      return Err(
        XrfError::invalid(format!(
          "{} of {} maps were not made",
          targets.len() - drawn,
          targets.len()
        ))
        .into(),
      );
    }

    if drawn > 1 && !is_dry_run {
      xrf_output::success!(
        output,
        "Drew {drawn} maps into {} in {}",
        format_path(directory),
        xrf_units::format_duration(started_at.elapsed())
      );
    }

    Ok(())
  }
}
