use std::sync::Arc;
use std::time::Instant;

use rayon::ThreadPool;
use xrf_error::XrfResult;
use xrf_game_server::{GameLoadParts, GameLoadProgress};
use xrf_game_state::{GameLevelSession, GameLoadRequest, GameSession, GameSessionOpening, GameSessionReadContext};
use xrf_level_source::LevelEnvironment;
use xrf_world::WorldLevelSource;

use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::input::game_controls::GameControls;
use crate::load::game_opening_start::GameOpeningStart;
use crate::load::game_presentation_host::GamePresentationHost;
use crate::load::game_presentation_load::GamePresentationLoad;
use crate::sound::game_sound_cues::GameSoundCues;
use crate::view::camera_effects::game_camera_effects_config::GameCameraEffectsConfig;
use crate::visual::game_object_visuals::GameObjectVisuals;
use crate::visual::game_player_hud::GamePlayerHud;

/// A session opened with what presentation shows it by, with presentation's host (audio server, shader overrides,
/// items): the world level source and its environment, how the loop's sounds are heard, the camera effects, the
/// crosshair, the controls, the looks of online objects and the player's hands. It knows nothing of the window, render
/// thread or loop.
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
  /// Opens what `request` asks from `start`'s spawn with the run's host, by the build `start` names: the simulation's
  /// opening on `pool` (the session and the actor's level read at once), each stage reported to `progress`, then what
  /// presentation shows the session by: the level's drawn source and the player's hands holding the game's weapons.
  ///
  /// # Errors
  ///
  /// Returns the simulation's opening's error (`GameSessionOpening::open`).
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
    let source: Arc<dyn WorldLevelSource> = Arc::new(GamePresentationLoad::read_level(
      &host.presentation,
      host.game.get_file_system(),
      &level,
      pool,
    ));
    let player_hud: Arc<GamePlayerHud> = Arc::new(GamePlayerHud::new(
      Arc::clone(&session.state.static_data.weapons),
      presentation.hands,
    ));

    log::info!("Level '{level_name}' opened in {:.1?}", started.elapsed());

    Ok(Self {
      session,
      environment: level.get_environment().cloned(),
      host: host.presentation,
      source,
      sound_cues: presentation.sound_cues,
      camera_effects: presentation.camera_effects,
      crosshair: presentation.crosshair,
      controls: presentation.controls,
      object_visuals: Arc::new(presentation.object_visuals),
      player_hud,
    })
  }
}
