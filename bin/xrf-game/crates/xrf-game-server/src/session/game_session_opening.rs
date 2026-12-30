use std::sync::Arc;

use xrf_build_info::BuildInfo;
use xrf_error::XrfResult;
use xrf_game_state::GameWorldStart;
use xrf_physics::PhysicsWorld;

use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::level::game_level::GameLevel;
use crate::session::game_level_loader::GameLevelLoader;
use crate::session::game_level_session::GameLevelSession;
use crate::session::game_session::GameSession;
use crate::session::game_session_parts::GameSessionParts;
use crate::session::game_session_request::GameSessionRequest;
use crate::session::read::game_session_read::GameSessionRead;
use crate::session::read::game_session_read_context::GameSessionReadContext;
use crate::session::read::game_session_read_stage::GameSessionReadStage;

/// Opening of a session in a world, used by every run, with a window or without.
pub(crate) struct GameSessionOpening<'a> {
  /// Game to open, with its movement mode and recording.
  pub(crate) request: &'a GameSessionRequest,
  /// Host of the run: its tree, configs and materials.
  pub(crate) host: Arc<GameHost>,
  /// World the game starts in.
  pub(crate) world: GameWorldStart,
  /// Build named in the session's saves.
  pub(crate) build: BuildInfo,
}

impl GameSessionOpening<'_> {
  /// Opens the session on `context`'s pool. The world's opened level and then its physics read beside the recording,
  /// the new game and the AI map, and the stages are reported to `context`'s observer.
  ///
  /// # Errors
  ///
  /// Returns the first error of the session's read, then of the level, then of `GameSession::open`.
  pub(crate) fn open(self, context: GameSessionReadContext<'_>) -> XrfResult<GameLevelSession> {
    let Self {
      request,
      host,
      world,
      build,
    } = self;
    let GameSessionReadContext { pool, observer } = context;
    // Copied, as the session's read takes the world.
    let level_name: String = world.level.name.clone();
    let tree: &GameFileSystem = host.get_file_system();
    // The level and the session's read share nothing, so both read on the pool in parallel.
    let (read, opened): (XrfResult<GameSessionRead>, XrfResult<(GameLevel, PhysicsWorld)>) = pool.join(
      || GameSessionRead::read(request, Arc::clone(&host), world, context),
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
    // Checked first, so an unusable recording or a replay of another world is the reported error.
    let read: GameSessionRead = read?;
    let (level, physics): (GameLevel, PhysicsWorld) = opened?;
    let session: GameSession = GameSession::open(read, GameSessionParts::of_level(&level, physics, tree, build), pool)?;

    Ok(GameLevelSession { session, level })
  }
}
