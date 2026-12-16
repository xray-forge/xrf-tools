use xrf_error::XrfResult;
use xrf_game_config::{ConfigIssueLog, ConfigIssues, ConfigSource};
use xrf_game_server::{GameConfigs, GameHost};
use xrf_game_state::GameSpawnStart;

use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::input::game_controls::GameControls;
use crate::sound::game_sound_cues::GameSoundCues;
use crate::view::camera_effects::game_camera_effects_config::GameCameraEffectsConfig;
use crate::view::camera_effects::game_head_bob_config::GameHeadBobConfig;
use crate::visual::game_hands::GameHands;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// What presentation starts a new game with, read from the run's host and the spawn before the simulation's read
/// (`GameSessionRead`) takes it: the controls, the sounds' first-person volumes, the camera effects, the crosshair, the
/// player's hands and the looks of spawn objects when online.
pub struct GamePresentationStart {
  /// Tree controls, under the player bindings.
  pub(crate) controls: GameControls,
  /// Plays the sounds the loop chose at the first-person volumes from `[hud_sound]`.
  pub(crate) sound_cues: GameSoundCues,
  /// Camera effects over the actor's drawn view: the head bob from `[bobbing_effector]` and the tree's move effects.
  pub(crate) camera_effects: GameCameraEffectsConfig,
  /// The HUD's crosshair, from `[hud_cursor]`.
  pub(crate) crosshair: GameCrosshairConfig,
  /// The player's first-person hands, from `[actor_hud_05]`.
  pub(crate) hands: GameHands,
  /// Looks of spawn objects when online, owned by presentation outside the state.
  pub(crate) object_visuals: GameObjectVisuals,
}

impl GamePresentationStart {
  /// Reads presentation's start from `game`'s tree and configs and `start` as the spawn placed it, before the game's
  /// own start takes it, logging its config issues as a block of their own.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree's controls file cannot be read, or the tree cannot be searched for the camera
  /// effects.
  pub(crate) fn read(game: &GameHost, start: &GameSpawnStart) -> XrfResult<Self> {
    let configs: &GameConfigs = game.get_configs();
    let mut issues: ConfigIssues = ConfigIssues::default();
    let sound_cues: GameSoundCues = GameSoundCues::of_system(configs.get_system(), &mut issues);
    let head_bob: GameHeadBobConfig = GameHeadBobConfig::of_system(configs.get_system(), &mut issues);
    let crosshair: GameCrosshairConfig = GameCrosshairConfig::of_system(configs.get_system(), &mut issues);
    let controls: GameControls = GameControls::of_project(configs.get_project(), &mut issues)?;

    ConfigIssueLog {
      target: module_path!(),
      subject: "Presentation config",
    }
    .warn(issues.iter());

    let object_visuals: GameObjectVisuals = GameObjectVisuals::of_spawn(&start.spawn.placed, &start.objects, configs);

    log::info!(
      "{} spawn-placed objects marked beyond their class",
      object_visuals.count_marks()
    );

    let camera_effects: GameCameraEffectsConfig = GameCameraEffectsConfig::read(game.get_file_system(), head_bob)?;
    let hands: GameHands = GameHands::of_system(configs.get_system());

    Ok(Self {
      controls,
      sound_cues,
      camera_effects,
      crosshair,
      hands,
      object_visuals,
    })
  }
}
