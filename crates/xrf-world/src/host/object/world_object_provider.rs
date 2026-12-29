use std::time::Instant;

use crate::host::object::world_object_frame::WorldObjectFrame;
use crate::host::object::world_object_read::WorldObjectRead;

/// Host source of a scene's objects, replacing the level's spawn ([`crate::World::set_object_provider`]).
///
/// The world places the objects it returns, reads their visuals through the level source, lights them, and removes
/// those it stops returning. It is read once per scene frame on the render thread under the world lock, so a read must
/// not do I/O, wait on host work, or allocate once the frame has grown.
pub trait WorldObjectProvider: Send + Sync + 'static {
  /// Fills the empty `frame` with the host's state at `now`, all of it from one moment.
  ///
  /// Objects and their lights are appended only when the revision `known` is out of date, with `Changed` returned;
  /// otherwise the read returns `Unchanged`. `Waiting` fills nothing and keeps the scene's objects unloaded until the
  /// host has some.
  fn read(&self, now: Instant, known: Option<u64>, frame: &mut WorldObjectFrame) -> WorldObjectRead;
}
