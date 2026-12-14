use xrf_error::XrfResult;
use xrf_game_config::{ConfigIssueLog, ConfigIssues, ConfigSource};
use xrf_game_state::{GameConfigs, GameSpawnStart};

use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::input::game_controls::GameControls;
use crate::sound::game_sound_cues::GameSoundCues;
use crate::view::camera_effects::game_head_bob_config::GameHeadBobConfig;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// What presentation starts a new game with, read from the run's configs and the spawn before the simulation's read
/// (`GameSessionRead`) takes it: the controls, the sounds' first-person volumes, the head bob, the crosshair and the looks of spawn
/// objects when online.
pub(crate) struct GamePresentationStart {
  /// Tree controls, under the player bindings.
  pub(crate) controls: GameControls,
  /// Plays the sounds the loop chose at the first-person volumes from `[hud_sound]`.
  pub(crate) sound_cues: GameSoundCues,
  /// The head bob over the actor's drawn view, from `[bobbing_effector]`.
  pub(crate) head_bob: GameHeadBobConfig,
  /// The HUD's crosshair, from `[hud_cursor]`.
  pub(crate) crosshair: GameCrosshairConfig,
  /// Looks of spawn objects when online, owned by presentation outside the state.
  pub(crate) object_visuals: GameObjectVisuals,
}

impl GamePresentationStart {
  /// Reads presentation's start from `configs` and `start` as the spawn placed it, before the game's own start takes
  /// it, logging its config issues as a block of their own.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree's controls file cannot be read.
  pub(crate) fn read(configs: &GameConfigs, start: &GameSpawnStart) -> XrfResult<Self> {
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

    Ok(Self {
      controls,
      sound_cues,
      head_bob,
      crosshair,
      object_visuals,
    })
  }
}
