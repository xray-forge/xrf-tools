use xrf_game_alife::Alife;
use xrf_game_hooks::HookRegistry;
use xrf_game_navigation::LocomotionConfig;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::host::game_configs::GameConfigs;
use crate::host::game_player_config::GamePlayerConfig;
use crate::input::game_controls::GameControls;
use crate::time::game_clock::GameClock;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// New game start read from the tree spawn and configs while the level opens: spawn objects and the player, A-Life,
/// default hook registry, start graph level, player and creature configs and the configs the run keeps.
pub(crate) struct GameStart {
  pub(crate) objects: ObjectRegistry,
  pub(crate) player: ObjectId,
  pub(crate) alife: Alife,
  /// Day clock from `[alife]`.
  pub(crate) clock: GameClock,
  pub(crate) hooks: HookRegistry,
  pub(crate) graph_level: Option<u8>,
  pub(crate) player_config: GamePlayerConfig,
  /// Creatures' speeds and turning rates by section.
  pub(crate) locomotion: LocomotionConfig,
  /// Tree controls, under the player bindings.
  pub(crate) controls: GameControls,
  pub(crate) configs: GameConfigs,
  /// Looks of spawn objects when online, owned by presentation outside the state.
  pub(crate) object_visuals: GameObjectVisuals,
}
