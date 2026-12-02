use xrf_game_objects::ObjectLifecycle;

use crate::state::game_level_state::GameLevelState;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;

impl GameState {
  /// Takes what the registry's methods did to objects since the last hand-off and hands it to every system keeping
  /// state by object id. Every field is named, so a new field does not build until it takes the lifecycle or is skipped
  /// with a reason.
  pub(crate) fn hand_on_lifecycle(&mut self) {
    let lifecycle: ObjectLifecycle = self.progress.objects.take_lifecycle();

    if lifecycle.is_empty() {
      return;
    }

    let Self {
      progress:
        GameProgress {
          // Numbers and the player's id, which the registry never releases while the game runs.
          seed: _,
          time: _,
          player: _,
          // Wrote the lifecycle and keeps its own tables with it.
          objects: _,
          // Its schedule keeps no row per object: its cursor is an id the walk passes on once it names nothing.
          alife: _,
        },
      // The physics world holds the walking player alone, and the graph level is a number.
      level: GameLevelState {
        physics: _,
        graph_level: _,
      },
      // The player's own, no other object's.
      movement: _,
      // Functions by name, keyed by no object.
      hooks: _,
    } = self;
  }
}
