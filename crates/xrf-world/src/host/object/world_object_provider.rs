use std::time::Instant;

use crate::host::object::world_object_frame::WorldObjectFrame;
use crate::host::object::world_object_read::WorldObjectRead;

/// Host source of a scene's objects, replacing the level's spawn ([`crate::World::set_object_provider`]), as the game's
/// simulation does. The world places what it returns, reads visuals through the level source, lights them, and removes
/// what it stops returning. It is read once per scene frame, on the render thread under the world lock, so a read must
/// not do I/O, wait on host work or allocate once the frame has grown.
pub trait WorldObjectProvider: Send + Sync + 'static {
  /// Fills the empty `frame` with what stands at `now`, all of it from one moment of the host. Its objects are appended
  /// only when `known` is no longer current, answering `Changed` with their revision; else it answers `Unchanged`. It
  /// answers `Waiting`, filling nothing, before it has anything, which keeps the scene's objects unloaded.
  fn read(&self, now: Instant, known: Option<u64>, frame: &mut WorldObjectFrame) -> WorldObjectRead;
}
