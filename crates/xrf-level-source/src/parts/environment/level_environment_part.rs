use std::sync::Arc;

use xrf_environment::{EnvironmentCatalog, EnvironmentReadOptions, EnvironmentReader, LevelWeather};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx_project::LtxProject;
use xrf_session::{SessionPart, SessionSnapshot};
use xrf_vfs::XraySearch;

use crate::level::{LevelConfigs, SelectedLevel};
use crate::parts::LevelEnvironment;
use crate::report::LevelReport;

/// Change event name of the environment part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_ENVIRONMENT_PART: &str = "environment";

/// Game environment configs as the level's engine reads them, and the cycles the level plays.
pub struct LevelEnvironmentPart;

impl SessionPart for LevelEnvironmentPart {
  type Value = XrfResult<Arc<LevelEnvironment>>;

  const NAME: &'static str = LEVEL_ENVIRONMENT_PART;
}

impl LevelEnvironmentPart {
  /// Returns the open level's environment, read through `search` on first request and kept.
  ///
  /// # Errors
  ///
  /// Returns the config read error, repeated on later requests.
  pub fn get(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<Arc<LevelEnvironment>> {
    current.parts.get_or_record::<Self>(search, |search| {
      let project: LtxProject = LevelConfigs::of(current).open(search)?;
      let catalog: EnvironmentCatalog = EnvironmentReader::read_opt(
        &project,
        &EnvironmentReadOptions::default().with_engine(current.engine.engine),
      )
      .map_err(|error| XrfError::invalid(format!("Failed to read the game's environment configs: {error}")))?;
      // A level the game does not know by name plays the `[default]` weathers, as one `game.ltx` leaves out does.
      let level: String = current.source.get_name().unwrap_or_default();
      let weather: LevelWeather = EnvironmentReader::read_level_weather(&project, &catalog, &level)
        .map_err(|error| XrfError::invalid(format!("Failed to read which weathers level '{level}' plays: {error}")))?;

      let environment: LevelEnvironment = LevelEnvironment {
        catalog: Arc::new(catalog),
        weather,
      };

      if environment.list_offered().is_empty()
        && let Some(start) = environment.get_start_cycle()
      {
        LevelReport::unfollowed_weathers(&current.source, &environment.weather.key, &start.name);
      }

      Ok(Arc::new(environment))
    })
  }
}
