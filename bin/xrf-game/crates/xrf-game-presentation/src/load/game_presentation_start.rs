use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_config::{ConfigIssueLog, ConfigIssues, ConfigSource};
use xrf_game_server::{GameConfigs, GameHost};

use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::input::game_controls::GameControls;
use crate::input::game_input_actions::GameInputActions;
use crate::sound::game_sound_cues::GameSoundCues;
use crate::view::camera_effects::game_camera_effects_config::GameCameraEffectsConfig;
use crate::view::camera_effects::game_head_bob_config::GameHeadBobConfig;
use crate::visual::game_hands::GameHands;

/// Presentation's part of a new game, read from the run's host.
pub struct GamePresentationStart {
  /// Controls of the tree, under the player's bindings.
  pub(crate) controls: GameControls,
  /// Actions that keys may be bound to.
  pub(crate) actions: GameInputActions,
  /// Converter of the sounds the loop chose, with the tree's sound definitions and first-person volumes.
  pub(crate) sound_cues: GameSoundCues,
  /// Camera effects over the actor's view: the head bob from `[bobbing_effector]` and the tree's move effects.
  pub(crate) camera_effects: GameCameraEffectsConfig,
  /// Crosshair of the HUD, from `[hud_cursor]`.
  pub(crate) crosshair: GameCrosshairConfig,
  /// First-person hands, from `[actor_hud_05]`.
  pub(crate) hands: GameHands,
}

impl GamePresentationStart {
  /// Reads the start from `game`'s tree and configs, logging its config issues in one block.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree's controls file cannot be read, or the tree cannot be searched for the camera
  /// effects.
  pub(crate) fn read(game: &GameHost) -> XrfResult<Self> {
    let configs: &GameConfigs = game.get_configs();
    let mut issues: ConfigIssues = ConfigIssues::default();
    let sound_cues: GameSoundCues = GameSoundCues::of_system(
      configs.get_system(),
      Arc::clone(game.get_sound_definitions()),
      &mut issues,
    );
    let head_bob: GameHeadBobConfig = GameHeadBobConfig::of_system(configs.get_system(), &mut issues);
    let crosshair: GameCrosshairConfig = GameCrosshairConfig::of_system(configs.get_system(), &mut issues);
    let actions: GameInputActions = GameInputActions::new(&game.get_definitions().input_actions);
    let controls: GameControls = GameControls::of_project(configs.get_project(), &actions, &mut issues)?;

    GameInputActions::check(&game.get_definitions().input_actions, &mut issues);

    ConfigIssueLog {
      target: module_path!(),
      subject: "Presentation config",
    }
    .warn(issues.iter());

    let camera_effects: GameCameraEffectsConfig = GameCameraEffectsConfig::read(game.get_file_system(), head_bob)?;
    let hands: GameHands = GameHands::of_system(configs.get_system());

    Ok(Self {
      controls,
      actions,
      sound_cues,
      camera_effects,
      crosshair,
      hands,
    })
  }
}
