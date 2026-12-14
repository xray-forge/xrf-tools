use std::sync::Arc;
use std::time::Instant;

use rayon::ThreadPool;
use xrf_build_info::build_info;
use xrf_error::XrfResult;
use xrf_game_config::ConfigSource;
use xrf_game_state::{
  GameConfigs, GameFileSystem, GameHost, GameLevelSession, GameLoadRequest, GameSession, GameSessionOpening,
  GameSessionReadContext,
};
use xrf_level_presentation::LevelRenderSource;
use xrf_level_source::LevelEnvironment;
use xrf_world::WorldLevelSource;

use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::input::game_controls::GameControls;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_opening_start::GameOpeningStart;
use crate::load::game_presentation_host::GamePresentationHost;
use crate::sound::game_sound_cues::GameSoundCues;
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
  /// Opens what `request` asks from `start`'s spawn with the run's host, by this build: the simulation's opening on
  /// `pool` (the session and the actor's level read at once), each stage reported to `progress`, then what presentation
  /// shows the session by: the level's drawn source, the camera effects and the player's hands.
  ///
  /// # Errors
  ///
  /// Returns the simulation's opening's error (`GameSessionOpening::open`), else camera effects that do not read.
  pub(crate) fn open(
    request: &GameLoadRequest,
    start: GameOpeningStart,
    pool: &Arc<ThreadPool>,
    progress: &GameLoadProgress,
  ) -> XrfResult<Self> {
    let started: Instant = Instant::now();
    let GameOpeningStart {
      host,
      spawn,
      presentation,
    } = start;
    // Kept apart from the spawn, which the opening takes.
    let level_name: String = spawn.level.name.clone();
    let game_host: &Arc<GameHost> = host.get_host();
    let tree: &GameFileSystem = game_host.get_file_system();
    let configs: &GameConfigs = game_host.get_configs();
    let GameLevelSession { session, level } = GameSessionOpening {
      request,
      host: Arc::clone(game_host),
      spawn,
      build: build_info!(),
    }
    .open(GameSessionReadContext {
      pool,
      observer: progress,
    })?;
    // The level's drawn source shares the visuals the session's bodies and shells read through.
    let source: Arc<dyn WorldLevelSource> = Arc::new(pool.install(|| {
      xrf_profiler::scope!("load level source");
      LevelRenderSource::new(
        Arc::clone(level.get_snapshot()),
        Arc::clone(tree.get_host()),
        host.get_audio().clone(),
      )
    }));
    let camera_effects: GameCameraEffectsConfig = GameCameraEffectsConfig::read(tree, presentation.head_bob)?;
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
