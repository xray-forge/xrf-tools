use xrf_game_loop::LoopState;
use xrf_game_objects::{ObjectId, ObjectRelease};

use crate::state::game_state::GameState;

impl GameState {
  /// Releases object `id` and everything it holds between ticks, and passes the release to every system. Returns
  /// `false` for a missing object.
  pub fn release(&mut self, id: ObjectId) -> bool {
    let released: ObjectRelease = self.world.objects.release(id);

    self.apply_deferred();

    !released.is_empty()
  }
}
