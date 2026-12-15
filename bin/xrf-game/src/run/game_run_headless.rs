use std::sync::Arc;

use rayon::ThreadPool;
use xrf_build_info::build_info;
use xrf_error::{XrfError, XrfResult};
use xrf_game_state::{
  GameHost, GameLevelSession, GameReplayVerdict, GameSessionOpening, GameSessionReadContext, GameSpawnStart,
  GameStateRun,
};
use xrf_job::ExecutionRequest;

use crate::arguments::game_arguments::GameArguments;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::run::game_run::GameRun;
use crate::run::game_run_end::GameRunEnd;

impl GameRun {
  /// Replays the recording `arguments` name to its end with nothing presenting it (`--headless`): the host opened from
  /// the tree, the recording's spawn read, the simulation opened on the pool a windowed run builds, then run until the
  /// replay's verdict, each stage of the load timed in the log as a windowed load times it.
  ///
  /// # Errors
  ///
  /// Returns an error for conflicting arguments, a tree, spawn, recording or session that does not open, or a loop
  /// that faults or stops before the recording's end.
  pub fn run_headless(arguments: &GameArguments) -> XrfResult<GameRunEnd> {
    // The arguments' check lets a headless run through only with a replay, which always starts a game.
    let Some(request) = arguments.read_start()? else {
      return Err(XrfError::internal("a headless run started no replay"));
    };
    let pool: Arc<ThreadPool> = Arc::new(ExecutionRequest::Auto.resolve().build_pool()?);
    let progress: GameLoadProgress = GameLoadProgress::new(&[
      GameLoadStage::Spawn,
      GameLoadStage::Game,
      GameLoadStage::Level,
      GameLoadStage::Physics,
    ]);
    let host: Arc<GameHost> = Arc::new(GameHost::open(&request.tree, &pool)?);
    let spawn: GameSpawnStart = progress.run(GameLoadStage::Spawn, || {
      xrf_profiler::scope!("load spawn");
      GameSpawnStart::read(host.get_file_system(), &request.spawn)
    })?;
    // The level is read for the session's start camera and visuals alone, and let go before the run starts.
    let GameLevelSession { session, .. } = GameSessionOpening {
      request: &request,
      host,
      spawn,
      build: build_info!(),
    }
    .open(GameSessionReadContext {
      pool: &pool,
      observer: &progress,
    })?;
    let verdict: GameReplayVerdict = GameStateRun::start(session)?.wait_verdict()?;

    Ok(GameRunEnd::Replayed(verdict))
  }
}
