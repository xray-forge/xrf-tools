use std::sync::Arc;

use xrf_build_info::BuildInfo;
use xrf_error::XrfResult;
use xrf_game_state::GameSpawnStart;
use xrf_physics::PhysicsWorld;

use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::level::game_level::GameLevel;
use crate::session::game_level_loader::GameLevelLoader;
use crate::session::game_level_session::GameLevelSession;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_session::GameSession;
use crate::session::game_session_parts::GameSessionParts;
use crate::session::read::game_session_read::GameSessionRead;
use crate::session::read::game_session_read_context::GameSessionReadContext;
use crate::session::read::game_session_read_stage::GameSessionReadStage;

/// One opening of the simulation from a spawn's start: what `request` asks, with the run's `host`, by the `build` its
/// saves name. Every run opens its session through it, windowed or not.
pub(crate) struct GameSessionOpening<'a> {
  /// What the opening opens: the game, its mode and its recording.
  pub(crate) request: &'a GameLoadRequest,
  /// The run's tree, configs and materials.
  pub(crate) host: Arc<GameHost>,
  /// The spawn the game starts from, as read.
  pub(crate) spawn: GameSpawnStart,
  /// The build running the session, which its saves name.
  pub(crate) build: BuildInfo,
}

impl GameSessionOpening<'_> {
  /// Opens the session: the actor's level, then its physics over the level's collision form, read on `context`'s pool
  /// beside the simulation's read (the recording, the new game and the level's AI map), each stage told to its
  /// observer, then the session over both, its bodies, props' shells and the hands' motions reading visuals through
  /// that level for the whole game.
  ///
  /// # Errors
  ///
  /// Returns the simulation's read's error (a recording that cannot be written or does not read, an unreadable config
  /// or collision), else the level's, else a session that does not open (`GameSession::open`).
  pub(crate) fn open(self, context: GameSessionReadContext<'_>) -> XrfResult<GameLevelSession> {
    let Self {
      request,
      host,
      spawn,
      build,
    } = self;
    let GameSessionReadContext { pool, observer } = context;
    // Kept apart from the spawn, which the simulation's read takes.
    let level_name: String = spawn.level.name.clone();
    let tree: &GameFileSystem = host.get_file_system();
    // The level and the simulation's read share nothing until the session is put together, so both read on the pool
    // at once; the simulation's read opens the recording first and then reads its own parts at once.
    let (read, opened): (XrfResult<GameSessionRead>, XrfResult<(GameLevel, PhysicsWorld)>) = pool.join(
      || GameSessionRead::read(request, Arc::clone(&host), spawn, context),
      || {
        let level: GameLevel = GameSessionReadStage::Level.run(observer, || {
          xrf_profiler::scope!("load level");
          GameLevel::open(&host, &level_name, pool)
        })?;
        let physics: PhysicsWorld =
          GameSessionReadStage::Physics.run(observer, || GameLevelLoader::read_physics(&host, &level, &level_name))?;

        Ok((level, physics))
      },
    );
    // The simulation's read first, so a recording that cannot be written or does not read, or a replay of another
    // spawn, is the error told.
    let read: GameSessionRead = read?;
    let (level, physics): (GameLevel, PhysicsWorld) = opened?;
    let session: GameSession = GameSession::open(read, GameSessionParts::of_level(&level, physics, tree, build), pool)?;

    Ok(GameLevelSession { session, level })
  }
}
