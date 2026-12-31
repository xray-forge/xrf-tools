use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use xrf_build_info::BuildInfo;
use xrf_cache::AppCache;
use xrf_error::{XrfError, XrfResult};
use xrf_game_expression::{ExpressionRole, ExpressionRoleEntity, ExpressionRoles};
use xrf_game_movement::MovementMode;
use xrf_game_state::{
  GameDefinitions, GameState, GameWorldStart, NewGameOptions, ScenarioDefinition, ScenarioDefinitions,
};
use xrf_job::parallel::ThreadPool;

use crate::host::game_definition_files::GameDefinitionFiles;
use crate::host::game_host::GameHost;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::opening::game_run_host::GameRunHost;
use crate::load::opening::game_world_files::GameWorldFiles;
use crate::scenario::game_scenario_play::GameScenarioPlay;
use crate::scenario::game_scenario_report::GameScenarioReport;
use crate::session::game_level_loader::GameLevelLoader;
use crate::session::game_session::GameSession;
use crate::session::game_session_opening::GameSessionOpening;
use crate::session::game_session_request::GameSessionRequest;
use crate::session::read::game_session_read_context::GameSessionReadContext;

/// Runner of scenarios on a tree, one after another, with no window.
pub struct GameScenarioRunner {
  host: Arc<GameHost>,
  /// World of the tree, in which each scenario starts anew.
  world: GameWorldFiles,
  scenarios: ScenarioDefinitions,
  pool: Arc<ThreadPool>,
  build: BuildInfo,
}

impl GameScenarioRunner {
  /// Opens the tree at `root` on `pool`, for runs of `build`, and reads the scenarios of the files and directories at
  /// `paths`. Data derived from level files is kept in `cache`.
  ///
  /// # Errors
  ///
  /// Returns an error for a tree that does not mount, for configs, definitions, materials or levels that do not read,
  /// and for scenarios that are not there or have any issue, a warning among them.
  pub fn open(
    root: &Path,
    paths: &[PathBuf],
    cache: Option<&AppCache>,
    pool: Arc<ThreadPool>,
    build: BuildInfo,
  ) -> XrfResult<Self> {
    let (host, ()): (GameRunHost<()>, ()) = GameRunHost::open(
      root,
      cache.map(|cache| cache.open_derived_data(GameLevelLoader::LEVEL_STORE)),
      &pool,
      &GameLoadProgress::new(&[]),
      |_, _| (),
    )?;
    let definitions: &GameDefinitions = host.game.get_definitions();
    let scenarios: ScenarioDefinitions =
      GameDefinitionFiles::read_scenarios(paths, definitions)?.into_checked_definitions()?;
    let world: GameWorldFiles = pool.install(|| GameWorldFiles::read(host.game.get_file_system(), definitions))?;

    Ok(Self {
      host: host.game,
      world,
      scenarios,
      pool,
      build,
    })
  }

  /// Returns the scenarios to run: those of `names`, or every one without any.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a name that no scenario has, and for files without scenarios.
  pub fn select(&self, names: &[String]) -> XrfResult<Vec<String>> {
    if let Some(name) = names.iter().find(|name| self.scenarios.get(name).is_none()) {
      return Err(XrfError::invalid(match self.scenarios.find_closest(name) {
        Some(closest) => format!("no scenario is named '{name}'; did you mean '{closest}'?"),
        None => format!("no scenario is named '{name}'"),
      }));
    }

    let selected: Vec<String> = if names.is_empty() {
      self.scenarios.list_names().map(String::from).collect()
    } else {
      names.to_vec()
    };

    if selected.is_empty() {
      return Err(XrfError::invalid(
        "the files have no scenario to run: declare one as '[scenario.<name>]'",
      ));
    }

    Ok(selected)
  }

  /// Runs the scenario `name`. A game that does not open fails it.
  pub fn run(&self, name: &str) -> GameScenarioReport {
    let started: Instant = Instant::now();
    let report: GameScenarioReport = self
      .open_play(name)
      .map_or_else(
        |error| GameScenarioReport {
          name: String::from(name),
          error: Some(error.to_string()),
          ..GameScenarioReport::default()
        },
        |play| play.run(name),
      )
      .judged();

    log::info!("Scenario '{name}' ran in {:.1?}", started.elapsed());

    report
  }

  /// Opens the game of the scenario `name`, not stepped yet.
  ///
  /// # Errors
  ///
  /// Returns an error for a game that does not open, an object that it does not place, and a volume that no level has.
  pub(crate) fn open_play(&self, name: &str) -> XrfResult<GameScenarioPlay> {
    let scenario: &Arc<ScenarioDefinition> = self
      .scenarios
      .get(name)
      .ok_or_else(|| XrfError::invalid(format!("no scenario is named '{name}'")))?;
    let request: GameSessionRequest = self.create_request(scenario)?;
    let unknown: Vec<String> =
      self
        .scenarios
        .list_unknown_volumes(name, self.host.get_definitions(), self.world.contents.values());

    // Nobody is ever in such a volume, so an expectation that never finds one there would pass.
    if !unknown.is_empty() {
      return Err(XrfError::invalid(unknown.join("; ")));
    }

    let world: GameWorldStart = self.world.clone().create_start(&request, &self.host)?;
    let session: GameSession = GameSessionOpening {
      request: &request,
      host: Arc::clone(&self.host),
      world,
      build: self.build.clone(),
    }
    .open(GameSessionReadContext {
      pool: &self.pool,
      observer: &GameLoadProgress::new(&[]),
    })?
    .session;
    let roles: ExpressionRoles = Self::find_objects(scenario, &session.state)?;

    Ok(GameScenarioPlay::new(Arc::clone(scenario), roles, session))
  }

  fn create_request(&self, scenario: &ScenarioDefinition) -> XrfResult<GameSessionRequest> {
    Ok(GameSessionRequest {
      game: self.host.get_definitions().resolve_new_game(NewGameOptions {
        game: scenario.new_game.as_ref().map(|game| String::from(game.get_name())),
        seed: Some(u64::from(scenario.seed)),
        ..NewGameOptions::default()
      })?,
      saved: None,
      level: None,
      mode: MovementMode::Walk,
      recording: None,
      is_paused: false,
    })
  }

  /// Returns the objects of `scenario` in the new game `state`, by the names it gives them.
  fn find_objects(scenario: &ScenarioDefinition, state: &GameState) -> XrfResult<ExpressionRoles> {
    scenario
      .objects
      .0
      .iter()
      .map(|(name, key)| {
        Ok(ExpressionRoleEntity {
          role: ExpressionRole::new(name),
          entity: state.world.objects.find_by_placement(key).ok_or_else(|| {
            XrfError::invalid(format!(
              "the game has no object of the placement '{key}', which is '{name}'"
            ))
          })?,
        })
      })
      .collect()
  }
}
