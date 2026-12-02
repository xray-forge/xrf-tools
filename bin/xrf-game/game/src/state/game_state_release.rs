use xrf_game_objects::{ObjectId, ObjectRelease};

use crate::state::game_state::GameState;

impl GameState {
  /// Releases object `id` and everything it holds, and hands the release on to every system. Returns `false` for a
  /// missing object.
  pub fn release(&mut self, id: ObjectId) -> bool {
    let released: ObjectRelease = self.progress.objects.release(id);

    self.hand_on_lifecycle();

    !released.is_empty()
  }
}
