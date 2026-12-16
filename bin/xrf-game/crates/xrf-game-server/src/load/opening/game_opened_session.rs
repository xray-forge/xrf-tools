use std::sync::Arc;
use std::time::Instant;

use xrf_error::XrfResult;
use xrf_job::parallel::ThreadPool;
use xrf_level_source::LevelEnvironment;

use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::opening::game_opening_start::GameOpeningStart;
use crate::load::opening::game_run_host::GameRunHost;
use crate::session::game_level_session::GameLevelSession;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_session::GameSession;
use crate::session::game_session_opening::GameSessionOpening;
use crate::session::read::game_session_read_context::GameSessionReadContext;

/// A session opened with the parts a run showing it reads beside it: the run's host, the parts' start, what the level
/// is shown by and the level's environment.
pub(crate) struct GameOpenedSession<P: GameLoadParts> {
  pub(crate) session: GameSession,
  pub(crate) host: GameRunHost<P>,
  pub(crate) start: P::Start,
  pub(crate) level: P::Level,
  /// Level environment for weather; `None` when it does not read.
  pub(crate) environment: Option<Arc<LevelEnvironment>>,
}

impl<P: GameLoadParts> GameOpenedSession<P> {
  /// Opens what `request` asks from `start`'s spawn with the run's host, by the build `start` names: the simulation's
  /// opening on `pool` (the session and the actor's level read at once), each stage reported to `progress`, then what
  /// the level is shown by (`GameLoadParts::read_level`).
  ///
  /// # Errors
  ///
  /// Returns the simulation's opening's error (`GameSessionOpening::open`).
  pub(crate) fn open(
    request: &GameLoadRequest,
    start: GameOpeningStart<P>,
    pool: &Arc<ThreadPool>,
    progress: &GameLoadProgress,
  ) -> XrfResult<Self> {
    let started: Instant = Instant::now();
    let GameOpeningStart {
      host,
      spawn,
      start,
      build,
    } = start;
    // Kept apart from the spawn, which the opening takes.
    let level_name: String = spawn.level.name.clone();
    let GameLevelSession { session, level } = GameSessionOpening {
      request,
      host: Arc::clone(&host.game),
      spawn,
      build,
    }
    .open(GameSessionReadContext {
      pool,
      observer: progress,
    })?;
    let shown: P::Level = P::read_level(&host.parts, host.game.get_file_system(), &level, pool);

    log::info!("Level '{level_name}' opened in {:.1?}", started.elapsed());

    Ok(Self {
      session,
      environment: level.get_environment().cloned(),
      host,
      start,
      level: shown,
    })
  }
}
