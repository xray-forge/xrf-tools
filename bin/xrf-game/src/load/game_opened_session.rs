use std::sync::Arc;
use std::time::Instant;

use rayon::ThreadPool;
use xrf_build_info::build_info;
use xrf_error::{XrfError, XrfResult};
use xrf_game_config::ConfigSource;
use xrf_gamemtl::GameMtlFile;
use xrf_level_source::{LevelEnvironment, LevelRenderSource};
use xrf_physics::PhysicsWorld;
use xrf_world::WorldLevelSource;

use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::input::game_controls::GameControls;
use crate::level::game_level::GameLevel;
use crate::level::game_visual_source::GameVisualSource;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::game_presentation_host::GamePresentationHost;
use crate::load::game_presentation_start::GamePresentationStart;
use crate::session::game_level_loader::GameLevelLoader;
use crate::session::game_level_map::GameLevelMap;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;
use crate::session::game_session::GameSession;
use crate::session::game_session_parts::GameSessionParts;
use crate::session::game_session_recording::GameSessionRecording;
use crate::sound::game_sound_cues::GameSoundCues;
use crate::spawn::game_spawn_start::GameSpawnStart;
use crate::spawn::game_start::GameStart;
use crate::view::camera_effects::game_camera_effects_config::GameCameraEffectsConfig;
use crate::visual::game_hands::GameHands;
use crate::visual::game_object_visuals::GameObjectVisuals;
use crate::visual::game_player_hud::GamePlayerHud;

/// A session opened with what presentation shows it by, with the run's host (tree, configs, materials, audio server):
/// the world level source and its environment, how the loop's sounds are heard, the camera effects, the crosshair,
/// the controls, the looks of online objects and the player's hands. It knows nothing of the window, render thread or
/// loop.
pub(crate) struct GameOpenedSession {
  pub(crate) session: GameSession,
  pub(crate) host: Arc<GamePresentationHost>,
  /// Level source for the world.
  pub(crate) source: Arc<dyn WorldLevelSource>,
  /// Level environment for weather presentation; `None` when it does not read.
  pub(crate) environment: Option<Arc<LevelEnvironment>>,
  /// Plays the sounds the loop chose.
  pub(crate) sound_cues: GameSoundCues,
  /// Camera effects over the actor's drawn view.
  pub(crate) camera_effects: GameCameraEffectsConfig,
  /// The HUD's crosshair.
  pub(crate) crosshair: GameCrosshairConfig,
  /// Tree controls, under the player bindings.
  pub(crate) controls: GameControls,
  /// Looks of online objects, used by presentation to place them in the level.
  pub(crate) object_visuals: Arc<GameObjectVisuals>,
  /// The player's first-person hands and weapon, drawn by presentation.
  pub(crate) player_hud: Arc<GamePlayerHud>,
}

impl GameOpenedSession {
  /// Opens what `request` asks from `spawn` with the run's `host`: the actor's level, the new game, level physics and
  /// navigation grid, read in parallel on `pool` with each stage reported to `progress`, then the session over them.
  ///
  /// # Errors
  ///
  /// Returns an error for a recording that cannot be written or does not read, or an unreadable level, config or
  /// collision, or a session that does not open (`GameSession::open`).
  pub(crate) fn open(
    request: &GameLoadRequest,
    host: Arc<GamePresentationHost>,
    spawn: GameSpawnStart,
    pool: &Arc<ThreadPool>,
    progress: &GameLoadProgress,
  ) -> XrfResult<Self> {
    let started: Instant = Instant::now();
    // First, so a recording that cannot be written or does not read, or a replay of another spawn, stops the load
    // before the level is read.
    let recording: GameSessionRecording = GameSessionRecording::open(request, &spawn)?;
    let seed: u64 = request.game.get_seed();

    if let GameLoadSource::New { .. } = &request.game {
      log::info!("New game seed {seed}; start {} {seed} starts the same game", spawn.name);
    }

    // Kept apart from the spawn, which the new game's read takes.
    let level_name: &str = &spawn.level.name.clone();
    let game_host: &Arc<GameHost> = host.get_host();
    let tree: &GameFileSystem = game_host.get_file_system();
    let materials: &GameMtlFile = game_host.get_materials();
    let configs: &GameConfigs = game_host.get_configs();
    // The level, the new game and the level's physics read different files and share nothing until the state is put
    // together, so each reads on the pool at once.
    let mut level: Option<XrfResult<GameLevel>> = None;
    let mut start: Option<XrfResult<GameStart>> = None;
    let mut presentation: Option<GamePresentationStart> = None;
    let mut physics: Option<XrfResult<PhysicsWorld>> = None;
    let mut map: Option<XrfResult<GameLevelMap>> = None;

    pool.scope(|scope| {
      scope.spawn(|_| {
        level = Some(progress.run(GameLoadStage::Level, || {
          xrf_profiler::scope!("load level");
          GameLevel::open(tree, level_name, pool)
        }));
      });
      scope.spawn(|_| {
        start = Some(progress.run(GameLoadStage::Game, || {
          xrf_profiler::scope!("load new game");
          // Presentation's first, from the spawn as it placed its objects, before the game's start picks them.
          let read: GamePresentationStart = GamePresentationStart::read(configs, &spawn)?;
          let game: GameStart = GameStart::read(tree, configs, spawn, seed)?;

          log::info!(
            "{} objects wear a visual, {} spawn-placed ones marked beyond their class, {} traders of {} specific \
             characters",
            game.objects.get_visuals().len(),
            read.object_visuals.count_marks(),
            game.objects.get_traders().len(),
            game.objects.get_used_characters().len()
          );
          presentation = Some(read);

          Ok(game)
        }));
      });
      scope.spawn(|_| {
        physics = Some(progress.run(GameLoadStage::Physics, || {
          xrf_profiler::scope!("load physics");
          GameLevelLoader::read_physics(tree, level_name, materials)
        }));
      });
      // Read well inside the collision's time, so it reports under no stage of its own.
      scope.spawn(|_| {
        xrf_profiler::scope!("load navigation grid");
        map = Some(GameLevelLoader::read_map(tree, level_name));
      });
    });

    let unread = || XrfError::internal("a part of the level was not read");
    let level: GameLevel = level.ok_or_else(unread)??;
    let start: GameStart = start.ok_or_else(unread)??;
    let presentation: GamePresentationStart = presentation.ok_or_else(unread)?;
    let physics: PhysicsWorld = physics.ok_or_else(unread)??;
    let map: GameLevelMap = map.ok_or_else(unread)??;
    let source: Arc<dyn WorldLevelSource> = Arc::new(pool.install(|| {
      xrf_profiler::scope!("load level source");
      LevelRenderSource::new(
        Arc::clone(level.get_snapshot()),
        Arc::clone(tree.get_host()),
        host.get_audio().clone(),
      )
    }));
    let camera_effects: GameCameraEffectsConfig = GameCameraEffectsConfig::read(tree, presentation.head_bob)?;
    // Bodies, props' shells and the hands' motions read visuals through this first level's source for the whole game.
    let visuals: Arc<GameVisualSource> = Arc::new(GameVisualSource {
      source: Arc::clone(&source),
    });
    let session: GameSession = GameSession::open(
      request,
      GameSessionParts {
        host: Arc::clone(game_host),
        start,
        camera: level.get_start_camera(),
        skeletons: Arc::<GameVisualSource>::clone(&visuals),
        shells: visuals,
        physics,
        map,
        build: build_info!(),
        recording,
      },
      pool,
    )?;
    let hands: GameHands = GameHands::of_system(configs.get_system());
    let player_hud: Arc<GamePlayerHud> = Arc::new(GamePlayerHud::new(
      Arc::clone(&session.state.static_data.weapons),
      hands,
    ));

    log::info!("Level '{level_name}' opened in {:.1?}", started.elapsed());

    Ok(Self {
      session,
      environment: level.get_environment().cloned(),
      host,
      source,
      sound_cues: presentation.sound_cues,
      camera_effects,
      crosshair: presentation.crosshair,
      controls: presentation.controls,
      object_visuals: Arc::new(presentation.object_visuals),
      player_hud,
    })
  }
}
