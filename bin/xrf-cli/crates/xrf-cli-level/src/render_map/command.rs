use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::{
  EngineTargetArgument, InputArgument, JobsArgument, LtxDialectArgument, XrayRootsArguments,
};
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_cli_core::terminal::CliJob;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, WrittenFiles, format_path};
use xrf_job::ExecutionRequest;
use xrf_level_map_renderer::{
  LevelMapDrawing, LevelMapFormat, LevelMapLook, LevelMapPicture, LevelMapPlan, LevelMapRequest, LevelMapSource,
  LevelMapTree,
};
use xrf_level_source::{LevelConfigs, LevelEntry, LevelMapArea, LevelMapDescription, LevelMapPart, LevelSource};
use xrf_output::OutputOptions;
use xrf_renderer_contract::strip_texture_extension;
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XrayRoots, XraySearch, XrayVfsHost};
use xrf_world::WorldLevelFindings;

use crate::arguments::{LevelMapLookArguments, LevelMapRequestArguments};
use crate::level_map_rendering::LevelMapRendering;
use crate::render_map::report::LevelRenderMapReport;

#[derive(Default)]
pub(crate) struct RenderMapCommand;

impl RenderMapCommand {
  /// Finds the level called `name`, without case, among those `search` reaches.
  ///
  /// # Errors
  ///
  /// Returns an error that lists the levels there are when none has the name.
  pub(crate) fn find_level(search: &XraySearch, name: &str) -> XrfResult<LevelEntry> {
    let levels: Vec<LevelEntry> = LevelEntry::list(search)?;

    if let Some(level) = levels.iter().find(|level| level.name.eq_ignore_ascii_case(name)) {
      return Ok(level.clone());
    }

    Err(XrfError::not_found(if levels.is_empty() {
      format!("There is no level '{name}': the given roots have no levels")
    } else {
      format!(
        "There is no level '{name}'. The given roots have {}",
        levels
          .iter()
          .map(|level| level.name.as_str())
          .collect::<Vec<_>>()
          .join(", ")
      )
    }))
  }

  /// Returns the name of the map's file: that of the texture the level's own map shows, else `map_` and the level's
  /// name.
  pub(crate) fn get_file_name(level: &str, placement: Option<&LevelMapDescription>) -> String {
    let texture: Option<XrayLogicalPath> = placement
      .and_then(|map| map.texture.as_deref())
      .and_then(|texture| XrayLogicalPath::new(strip_texture_extension(texture)).ok());

    texture.map_or_else(
      || format!("map_{level}.png"),
      |texture| format!("{}.png", texture.file_name()),
    )
  }

  /// Warns about the parts of the level that the map lacks.
  fn print_findings(findings: &WorldLevelFindings, output: &OutputOptions) {
    let WorldLevelFindings {
      skipped,
      sectors,
      models,
    } = findings;

    for failure in sectors.iter().chain(models) {
      xrf_output::warning!(output, "The map lacks {}: {}", failure.name, failure.reason);
    }

    if !skipped.is_empty() {
      xrf_output::warning!(
        output,
        "The map lacks {} parts of the level's geometry, which --report lists",
        skipped.len()
      );
    }
  }
}

impl GenericCommand for RenderMapCommand {
  fn operation(&self) -> &'static str {
    "render-map"
  }

  fn input(&self) -> CommandInput {
    CommandInput::paths("Gamedata directory or installation that has the level. Repeat to layer roots")
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Draw a map of a level from above, as a PNG that is transparent where the level has nothing")
      .arg(
        Arg::new("level")
          .help("Name of the level, as its directory in levels")
          .short('l')
          .long("level")
          .required(true)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("dest")
          .help("Directory to write the map to, under the name of the level's own map, such as map_zaton.png")
          .short('d')
          .long("dest")
          .required(true)
          .value_parser(value_parser!(PathBuf)),
      );
    let command: Command = LevelMapLookArguments::declare(LevelMapRequestArguments::declare(command))
      .arg(
        Arg::new("dry-run")
          .help("Print the size and the file of the map without drawing it")
          .long("dry-run")
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new("force")
          .help("Overwrite an existing map")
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
    let level: LevelEntry = Self::find_level(&search, matches.get_one::<String>("level").expect("Expected a level"))?;
    let asset: LevelSource = LevelSource::Asset {
      logical_path: level.logical_path,
    };
    let placement: Option<LevelMapDescription> = LevelMapPart::read_checked(&asset, &search)?;
    let area: Option<LevelMapArea> =
      LevelMapRequestArguments::choose_area(matches, placement.as_ref().map(|map| map.area))?;
    let name: String = Self::get_file_name(&level.name, placement.as_ref());
    let directory: &PathBuf = matches.get_one::<PathBuf>("dest").expect("Expected a destination");
    let destination: PathBuf = directory.join(&name);

    if directory.is_file() {
      return Err(XrfError::invalid(format!("{} is a file, not a directory", format_path(directory))).into());
    }

    WrittenFiles::new(directory)
      .with_file(&name)
      .ensure_free(matches.get_flag("force"))?;

    let source: LevelMapSource = LevelMapTree {
      vfs,
      configs: LevelConfigs {
        roots,
        dialect: LtxDialectArgument::of(matches),
      },
      engine: EngineTargetArgument::of(matches),
    }
    .open(asset)?;
    let request: LevelMapRequest = LevelMapRequestArguments::of(matches, area, &source.get_volume()?);
    let plan: LevelMapPlan = request.plan()?;
    let mut look: LevelMapLook = LevelMapLookArguments::of(matches);

    look.weather = source.choose_weather(look.weather.as_deref())?;

    xrf_output::info!(
      output,
      "Map of {}: {}x{} pixels in {} tiles, {:.2} m a pixel, from {},{} to {},{}, heights {:.1} to {:.1} m, weather {}",
      level.name,
      plan.width,
      plan.height,
      plan.tiles,
      plan.metres_per_pixel,
      request.area.min_x,
      request.area.min_z,
      request.area.max_x,
      request.area.max_z,
      request.bottom,
      request.top,
      look.weather.as_deref().unwrap_or("none")
    );

    let weather: Option<String> = look.weather.clone();

    if matches.get_flag("dry-run") {
      context.set_result(|| LevelRenderMapReport::new(&level.name, &destination, &request, plan, weather, None))?;
      xrf_output::success!(output, "Would write {}", format_path(&destination));

      return Ok(());
    }

    let mut rendering: LevelMapRendering = LevelMapRendering::start(
      &search,
      JobsArgument::of(matches).unwrap_or(ExecutionRequest::Auto),
      look,
    )?;
    let LevelMapDrawing { map, findings, .. } = rendering
      .get_maps()
      .render(&CliJob::for_output(&output), &source, request)?
      .ok_or_else(|| XrfError::internal("The map was cancelled, which nothing here can do"))?;

    StagedFile::write_creating_directories(&destination, &LevelMapPicture::encode(map, LevelMapFormat::Png)?)?;
    Self::print_findings(&findings, &output);
    context
      .set_result(|| LevelRenderMapReport::new(&level.name, &destination, &request, plan, weather, Some(findings)))?;

    xrf_output::success!(
      output,
      "Drew {} in {}",
      format_path(&destination),
      xrf_units::format_duration(started_at.elapsed())
    );

    Ok(())
  }
}
