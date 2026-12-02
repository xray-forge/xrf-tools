use xrf_game_objects::{ObjectId, ObjectRelease};

use crate::state::game_level_state::GameLevelState;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;

impl GameState {
  /// Releases object `id` and everything it holds, and has every table keyed by object id forget them. Returns `false`
  /// for a missing object.
  pub fn release(&mut self, id: ObjectId) -> bool {
    let released: ObjectRelease = self.progress.objects.release(id);

    self.forget(&released);

    !released.is_empty()
  }

  /// Passes a release to every state table keyed by object id. Every field is named, so a new field does not build
  /// until it forgets released objects or is skipped with a reason.
  fn forget(&mut self, _released: &ObjectRelease) {
    let Self {
      progress:
        GameProgress {
          // Numbers and the player's id, which the registry never releases while the game runs.
          seed: _,
          time: _,
          player: _,
          // Its own tables forgot the objects as it released them.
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
