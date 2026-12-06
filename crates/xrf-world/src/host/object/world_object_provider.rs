use std::time::Instant;

use crate::host::object::world_host_cycle::WorldHostCycle;
use crate::host::object::world_host_effect::WorldHostEffect;
use crate::host::object::world_host_grass_bender::WorldHostGrassBender;
use crate::host::object::world_host_grass_shot::WorldHostGrassShot;
use crate::host::object::world_host_light::WorldHostLight;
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

  /// Appends the cycles its animated objects ([`WorldHostObject::is_animated`]) play at `now` to the empty `cycles`,
  /// once per scene frame after `read_transforms`, with the same bounds: each one's cycle on every partition it plays,
  /// every frame. A cycle named again while it plays only changes its rate; a new one blends in over the one playing on
  /// its partitions. Unknown keys and motions are ignored. The default appends nothing.
  fn read_cycles(&self, now: Instant, cycles: &mut Vec<WorldHostCycle>) {
    let _ = (now, cycles);
  }

  /// Moves the effects started since the last take into the empty `effects`, once per scene frame after `read_cycles`,
  /// with the same bounds; each is played once. One at an unknown key or a bone its object lacks plays nothing. The
  /// default takes nothing.
  fn take_effects(&self, effects: &mut Vec<WorldHostEffect>) {
    let _ = effects;
  }

  /// Appends the lights standing at `now` to the empty `lights`, once per scene frame after `take_effects`, with the same
  /// bounds: each one every frame it stands, gone the first frame it is not named. One at an unknown key or a bone its
  /// object lacks stands nowhere. The default appends nothing.
  fn read_lights(&self, now: Instant, lights: &mut Vec<WorldHostLight>) {
    let _ = (now, lights);
  }

  /// Appends the creatures bending the grass at `now` to the empty `benders`, once per scene frame after `read_lights`:
  /// each one every frame it moves through the level, gone the first frame it is not named. The default appends
  /// nothing.
  fn read_grass_benders(&self, now: Instant, benders: &mut Vec<WorldHostGrassBender>) {
    let _ = (now, benders);
  }

  /// Moves the shots fired since the last take into the empty `shots`, once per scene frame after
  /// `read_grass_benders`; each pushes the grass once. The default takes nothing.
  fn take_grass_shots(&self, shots: &mut Vec<WorldHostGrassShot>) {
    let _ = shots;
  }
}
