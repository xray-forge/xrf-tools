use std::sync::Arc;

use xrf_engine_target::XrayEngine;
use xrf_error::XrfResult;
use xrf_ltx::LtxResolution;
use xrf_ltx_project::LtxProject;
use xrf_vfs::XrayLogicalPath;

use crate::catalog::environment_catalog::EnvironmentCatalog;
use crate::catalog::environment_cycle_read::EnvironmentCycleRead;
use crate::catalog::environment_read_options::EnvironmentReadOptions;
use crate::catalog::read::environment_read_pass::EnvironmentReadPass;
use crate::level::LevelWeather;
use crate::weather::WeatherCycleId;

/// Reads a game's environment configs as one engine reads them.
pub struct EnvironmentReader;

impl EnvironmentReader {
  /// The config with a section for each level, which writes the level's `weathers`.
  const GAME: &'static str = "game.ltx";

  /// Reads every environment config into a catalog, with what the engine would refuse, misread or warn about.
  ///
  /// # Errors
  ///
  /// Returns an error only when the project cannot be listed or a path cannot be built; a config that is missing or
  /// fails to resolve is a finding.
  pub fn read(project: &LtxProject, engine: XrayEngine) -> XrfResult<EnvironmentCatalog> {
    Self::read_opt(project, &EnvironmentReadOptions::default().with_engine(engine))
  }

  /// Reads as [`Self::read`] does, with options.
  ///
  /// # Errors
  ///
  /// As [`Self::read`], and on cancellation.
  pub fn read_opt(project: &LtxProject, options: &EnvironmentReadOptions) -> XrfResult<EnvironmentCatalog> {
    EnvironmentReadPass::new(project, options).run()
  }

  /// Reads one cycle or effect by name, with the findings of its own config, or `None` where that config is missing or
  /// fails to resolve.
  ///
  /// Findings about the definitions it names come only from [`Self::read`].
  ///
  /// # Errors
  ///
  /// Returns an error in the cases of [`Self::read`], and on cancellation.
  pub fn read_cycle(
    project: &LtxProject,
    cycle: &WeatherCycleId,
    options: &EnvironmentReadOptions,
  ) -> XrfResult<Option<EnvironmentCycleRead>> {
    EnvironmentReadPass::new(project, options).run_cycle(cycle)
  }

  /// Resolves the cycles a level can play from the `weathers` of its `game.ltx` section, or `[default]` where it writes
  /// none, against the catalog's weather graphs.
  ///
  /// # Errors
  ///
  /// Returns an error when `game.ltx` exists but fails to resolve.
  pub fn read_level_weather(
    project: &LtxProject,
    catalog: &EnvironmentCatalog,
    level: &str,
  ) -> XrfResult<LevelWeather> {
    let path: XrayLogicalPath = project.config_path(Self::GAME)?;
    let is_present: bool = project.search().find(path.as_str())?.is_some();
    let game: Option<Arc<LtxResolution>> = if is_present {
      Some(project.read_resolution(&path)?)
    } else {
      None
    };
    let key: &str = game
      .as_deref()
      .and_then(|game| game.ltx.get_from(level, "weathers"))
      .unwrap_or(LevelWeather::DEFAULT_KEY);

    Ok(LevelWeather::resolve(level, key, &catalog.graphs))
  }
}
