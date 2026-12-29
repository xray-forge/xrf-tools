use xrf_error::XrfResult;
use xrf_game_config::{ConfigIssueLog, ConfigIssues, ConfigSource};
use xrf_game_server::{GameConfigs, GameHost};
use xrf_game_state::GameWorldStart;

use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::input::game_controls::GameControls;
use crate::sound::game_sound_cues::GameSoundCues;
use crate::view::camera_effects::game_camera_effects_config::GameCameraEffectsConfig;
use crate::view::camera_effects::game_head_bob_config::GameHeadBobConfig;
use crate::visual::game_hands::GameHands;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// Presentation's part of a new game, read from the run's host and the world before `GameSessionRead` takes the world.
pub struct GamePresentationStart {
  /// Controls of the tree, under the player's bindings.
  pub(crate) controls: GameControls,
  /// First-person volumes from `[hud_sound]` for the sounds the loop chose.
  pub(crate) sound_cues: GameSoundCues,
  /// Camera effects over the actor's view: the head bob from `[bobbing_effector]` and the tree's move effects.
  pub(crate) camera_effects: GameCameraEffectsConfig,
  /// Crosshair of the HUD, from `[hud_cursor]`.
  pub(crate) crosshair: GameCrosshairConfig,
  /// First-person hands, from `[actor_hud_05]`.
  pub(crate) hands: GameHands,
  /// Looks of the placed objects when online.
  pub(crate) object_visuals: GameObjectVisuals,
}

impl GamePresentationStart {
  /// Reads the start from `game`'s tree and configs and from the world's `start`, logging its config issues in one
  /// block.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree's controls file cannot be read, or the tree cannot be searched for the camera
  /// effects.
  pub(crate) fn read(game: &GameHost, start: &GameWorldStart) -> XrfResult<Self> {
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

    let object_visuals: GameObjectVisuals = GameObjectVisuals::of_placements(
      &start.placed.placements,
      &start.objects,
      &game.get_definitions().entities,
      configs,
    );

    log::info!(
      "{} placed objects marked as released or hidden until detected",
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
