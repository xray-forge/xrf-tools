# xrf-physics

Game physics on [Jolt](https://github.com/jrouwe/JoltPhysics) through `oxijolt`, wrapped in workspace types so no
other crate depends on the engine.

- `PhysicsLevel::of_cform(geometry, materials)` builds a level's collision from its `level.cform` and `gamemtl.xr`.
  - It makes one mesh per game material, tagged with the material id, its faces solid from the front as X-Ray winds them.
  - Characters do not collide with passable materials such as bushes (`flPassable` without `flActorObstacle`). Harmless
    ones go into a passable body; `flInjurious` ones go into a body only rays see.
  - The meshes build across the caller's pool. A large level takes under half a second on 12 cores, so build it off
    the game loop.
  - `save_state` serializes a built level, and `restore_state` checks and restores it in milliseconds. Name the bytes by
    `fingerprint(form, materials)`: the form's `LevelCformGeometry::hash_content`, the materials' face kinds and this
    crate's build revision.
  - `restore_state` is `unsafe`, the only such call in this crate. Jolt does not validate the inside of its records, so
    restore only bytes the game itself wrote, such as its own cache.
- `PhysicsWorld` holds the level and its character controllers, steps at the game loop's fixed rate, and uses X-Ray's
  gravity, twice Earth's. `cast_level_ray` returns every level face a ray crosses, passable ones included, as
  `LevelRayHit`s (distance, point, face normal, material) nearest first in an order that never depends on the
  engine's history, as a bullet's flight needs; characters are never hit. `cast_solid_ray` returns the distance to the
  first solid face, ignoring passable faces and characters, for line of sight. `is_box_in_solid` tells whether an
  oriented box touches a solid face from either side, ignoring the same things, for keeping a camera out of walls.
- An obstacle is a solid body of an `ObstacleShape`: its `ObstaclePart`s (boxes, spheres, cylinders and capsules in
  the obstacle's own space, as X-Ray's shell elements) joined once into one compound every obstacle of the form
  shares, built apart from any world. `create_obstacle` stands one at an `ObstaclePlace`, still (`Static`, a prop) or
  `Kinematic` (a creature's form, moved by `place_obstacle` each step); `remove_obstacle` takes it away. Every one
  sleeps, as nothing in the world is pushed: a step only sorts the bodies that moved, on the caller's thread. Characters
  collide with, stand on and climb obstacles as they do level faces, and `find_ground` meets their tops; level rays
  pass them, and a character standing on one names no ground material. A character whose settings name an
  `own_obstacle`, being the same body, passes through that one alone. `has_room` tells whether a character would
  stand somewhere clear of all it collides with.
- A character controller is a Jolt `CharacterVirtual` capsule shaped by `CharacterControllerSettings`, which default to
  X-Ray's standing actor. `move_character` moves it at a velocity, sliding along walls, climbing steps and sticking to
  the floor going down, and returns its `CharacterControllerState`: feet, `GroundState` (on ground, on steep ground, in
  air) and ground material. Creating a character and every move end by collecting its contacts where it stands, so a
  character made again on another's feet moves on bit for bit as it did: a load needs no Jolt state. `is_in_frame` says
  whether a point lies within the engine's `MAX_POSITION`, outside which no character can be made.
  `reshape_character` changes its height for crouching and standing up, and refuses where the new capsule does not fit.
- A `RagdollShape` is a body that falls limp: `RagdollPart`s, each hanging from one before it by a `JointRange`, built
  once and shared by every body of the form. The world keeps no ragdoll: `step_ragdolls` takes bodies as
  `RigidBodyState`s, drops those near enough to touch in a world of their own beside the level and the `StillBody`s
  near them, and writes their parts back. These worlds step side by side on the caller's pool, each with room for no
  more than it holds, since the engine makes and frees worlds one at a time. As the states are the
  whole of a fall, it goes on from a copy of them bit for bit, on any number of threads.

## Native library

`oxijolt` builds without its `prebuilt` feature, so the build never downloads. `cargo make fetch-sdks`
(`cli/sdks/fetch.mjs`) places oxijolt 2.0.1's release archive for this machine, Windows or Apple silicon, pinned by its
hash, in `.sdks/jolt`, and `JOLTC_LIB_DIR` in `.cargo/config.toml` points the build there. The archive's manifest must
match `oxijolt`'s features (`debug-renderer`); the Windows build needs AVX2 and FMA. The Linux CI job skips the crate,
since no Linux archive is fetched.

## Checks

Run `cargo test --locked -p xrf-physics` from the repository root.
