use xrf_game_objects::{ObjectId, ObjectRelease};

use crate::state::game_level_state::GameLevelState;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;

impl GameState {
  /// Releases object `id` and everything it holds from the registry, and has every table the game keeps by object id
  /// forget them, so no row outlives its object. `false` for an object that does not exist.
  pub fn release(&mut self, id: ObjectId) -> bool {
    let released: ObjectRelease = self.progress.objects.release(id);

    self.forget(&released);

    !released.is_empty()
  }

  /// Hands what a release let go to every table of the state kept by object id. Every field is named, so one added to
  /// the state does not build until it forgets released objects here or is left out with why.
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
