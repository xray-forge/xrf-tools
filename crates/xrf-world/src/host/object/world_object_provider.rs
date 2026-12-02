use std::time::Instant;

use crate::host::object::world_host_object::WorldHostObject;
use crate::host::object::world_host_transform::WorldHostTransform;
use crate::host::object::world_object_read::WorldObjectRead;

/// Host source of a scene's objects, replacing the level's spawn ([`crate::World::set_object_provider`]), as the game's
/// simulation does. The world places what it returns, reads visuals through the level source, lights them, and removes
/// what it stops returning. Reads run on the render thread under the world lock once per scene frame, so they must not
/// do I/O, wait on host work or allocate once the buffer has grown.
pub trait WorldObjectProvider: Send + Sync + 'static {
  /// Appends every object present at `now` to the empty `objects`, keys ascending and unique, and returns `Changed`
  /// with their revision. Returns `Unchanged` without appending when `known` is still current, and `Waiting` before it
  /// has anything, which keeps the scene's objects unloaded.
  fn read(&self, now: Instant, known: Option<u64>, objects: &mut Vec<WorldHostObject>) -> WorldObjectRead;

  /// Appends movable object transforms at `now` to the empty `transforms`, once per scene frame after `read`, with the
  /// same bounds. Only objects that moved are needed, in any order; unknown keys are ignored. The default appends
  /// nothing.
  fn read_transforms(&self, now: Instant, transforms: &mut Vec<WorldHostTransform>) {
    let _ = (now, transforms);
  }
}
