# xrf-physics

Game physics on [Jolt](https://github.com/jrouwe/JoltPhysics) through `oxijolt`, wrapped in workspace types so no
other crate depends on the engine.

- `PhysicsLevel::of_cform(geometry, materials)` builds a level's collision from its `level.cform` and `gamemtl.xr`: one
  mesh per game material, each tagged with the material id. Faces are flipped from X-Ray's clockwise winding, and
  passable materials such as bushes are kept out of what characters collide with (`flPassable` unless also
  `flActorObstacle`): in a passable body when harmless, in an injurious one only rays see when `flInjurious`. Its meshes
  build across the caller's pool, a large level in under half a second on 12 cores, so build it off the game loop.
  `save_state` keeps a built level as bytes named by its `fingerprint(form, materials)` (the key of the form as read,
  `LevelCformGeometry::hash_content`, the materials' face kinds and this crate's build revision), and `restore_state`
  turns them back in milliseconds after checking them. Restoring is `unsafe`, this crate's only such call: the engine
  does not check its records' insides, so restore only bytes the game itself wrote, such as its own cache.
- `PhysicsWorld` holds the level and its character controllers, steps at the game loop's fixed rate, and uses X-Ray's
  gravity, twice Earth's. `cast_level_ray` returns every level face a ray crosses, passable ones included, as
  `LevelRayHit`s (distance, point, face normal, material) nearest first in an order that never depends on the
  engine's history, as a bullet's flight needs; characters are never hit. `cast_solid_ray` answers how far the first
  solid face stands, seeing through passable faces and characters, as an eye's sight needs. `is_box_in_solid` says
  whether a turned box meets a solid face from either side, passing the same things, as a view kept out of walls needs.
- An obstacle is a solid body of an `ObstacleShape`: its `ObstaclePart`s (boxes, spheres, cylinders and capsules in
  the obstacle's own space, as X-Ray's shell elements) joined once into one compound every obstacle of the form
  shares, built apart from any world. `create_obstacle` stands one at an `ObstaclePlace`, still (`Static`, a prop) or
  `Kinematic` (a creature's form, moved by `place_obstacle` each step); `remove_obstacle` takes it away. Characters
  collide with, stand on and climb obstacles as they do level faces, and `find_ground` meets their tops; level rays
  pass them, and a character standing on one names no ground material.
- A character controller is a Jolt `CharacterVirtual` capsule shaped by `CharacterControllerSettings`, which default to
  X-Ray's standing actor. `move_character` moves it at a velocity, sliding along walls, climbing steps and sticking to
  the floor going down, and returns its `CharacterControllerState`: feet, `GroundState` (on ground, on steep ground, in
  air) and ground material. Creating a character and every move end by collecting its contacts where it stands, so a
  character made again on another's feet moves on bit for bit as it did: a load needs no Jolt state. `is_in_frame` says
  whether a point lies within the engine's `MAX_POSITION`, outside which no character can be made.
  `reshape_character` changes its height for crouching and standing up, and refuses where the new capsule does not fit.

## Native library

`oxijolt` builds without its `prebuilt` feature, so the build never downloads. `cargo make fetch-sdks`
(`cli/sdks/fetch.mjs`) places oxijolt 1.6.0's release archive for this machine, Windows or Apple silicon, pinned by its
hash, in `.sdks/jolt`, and `JOLTC_LIB_DIR` in `.cargo/config.toml` points the build there. The archive's manifest must
match `oxijolt`'s features (`debug-renderer`); the Windows build needs AVX2 and FMA. The Linux CI job skips the crate,
since no Linux archive is fetched.

## Checks

Run `cargo test --locked -p xrf-physics` from the repository root.
