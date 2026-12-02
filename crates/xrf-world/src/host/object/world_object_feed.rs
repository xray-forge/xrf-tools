use std::time::Instant;

use crate::host::object::world_fed_object::WorldFedObject;
use crate::host::object::world_fed_transform::WorldFedTransform;
use crate::host::object::world_object_read::WorldObjectRead;

/// Where a host that runs its own objects, as the game's simulation does, tells a scene which objects stand and where,
/// in place of the level's own spawn ([`crate::World::set_object_feed`]). The world stands what it answers, reads each
/// visual it names through the level's source, lights each where it stands, and takes out what it stops answering.
///
/// The world reads it on the render thread once a scene's frame, holding the world's lock, so a read must be bounded:
/// no I/O, no wait on the host's work, and no allocation once the buffer it appends to has grown to its size.
pub trait WorldObjectFeed: Send + Sync + 'static {
  /// Appends every object standing at `now`, the render frame's instant, to `objects`, which the world hands it
  /// empty, keys ascending and each once, and answers `Changed` with the revision they are at; or answers `Unchanged`,
  /// appending nothing, when `known` is that revision still. Before it has anything to stand it answers `Waiting`,
  /// which holds the scene's spawned objects unloaded: a level waiting on a feed does not stand ready.
  fn read(&self, now: Instant, known: Option<u64>, objects: &mut Vec<WorldFedObject>) -> WorldObjectRead;

  /// Appends where each movable object stands at `now` to `transforms`, which the world hands it empty, once a scene's
  /// frame after `read`, bounded as it is: those that moved since the last frame are enough, in any order, and a key
  /// that stands no movable object is let be. A feed with no movable object appends nothing.
  fn read_transforms(&self, now: Instant, transforms: &mut Vec<WorldFedTransform>) {
    let _ = (now, transforms);
  }
}
