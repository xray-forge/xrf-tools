use std::time::Instant;

use crate::host::world_host_view::WorldHostView;

/// Host source of a viewport's camera and clock each frame, replacing the world's controllers, as the game's simulation
/// does. It is read on the render thread once per viewport frame, so it must not wait on host work.
pub trait WorldViewProvider: Send + Sync + 'static {
  /// Returns the view to draw at `now`, the render frame instant.
  fn read(&self, now: Instant) -> WorldHostView;
}
