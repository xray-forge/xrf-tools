# xrf-physics

Game physics on [Jolt](https://github.com/jrouwe/JoltPhysics) through `oxijolt`, wrapped in workspace types so no
other crate depends on the engine.

## Level

`PhysicsLevel::of_cform(geometry, materials)` builds a level's collision from its `level.cform` and `gamemtl.xr`.

- It makes one mesh per game material, tagged with the material id. Faces are solid from the front, as X-Ray winds them.
- Characters pass through passable materials such as bushes (`flPassable` without `flActorObstacle`). Harmless ones
  still give the character its material; `flInjurious` ones are seen only by rays.
- The meshes build across the caller's pool. A large level takes under half a second on 12 cores, so build it off the
  game loop.
- `save_state` serializes a built level, and `restore_state` checks and restores it in milliseconds. Both take a
  `fingerprint(form, materials)`: the form's `LevelCformGeometry::hash_content`, the materials' face kinds and this
  crate's build revision.
- `restore_state` is `unsafe`, because Jolt does not validate the inside of its records. Restore only bytes the game
  itself wrote, such as its own cache.

## World

`PhysicsWorld` holds the level, its characters and its obstacles. It steps at the game loop's fixed rate under X-Ray's
gravity, twice Earth's. `is_in_frame` checks a point against the engine's `MAX_POSITION`, outside which no character or
body can be placed.

| Query                | Result                                                                                        |
| -------------------- | --------------------------------------------------------------------------------------------- |
| `cast_level_ray`     | Every level face a ray crosses, passable ones included, nearest first, for bullets            |
| `cast_solid_ray`     | Distance to the first solid level face, for line of sight                                     |
| `is_box_in_solid`    | Whether an oriented box touches a solid level face from either side, for keeping a camera out |
| `sweep_solid_sphere` | First solid level face or static obstacle a moving sphere meets, for thrown bodies            |
| `find_ground`        | Height of the first solid level face or obstacle below a point                                |
| `has_room`           | Whether a character would stand somewhere without overlapping what it collides with           |

The first three ignore obstacles and characters, and `sweep_solid_sphere` ignores kinematic obstacles and characters. The
order of `cast_level_ray` never depends on the engine's history.

## Characters

A character controller is a Jolt `CharacterVirtual` capsule shaped by `CharacterControllerSettings`, which default to
X-Ray's standing actor.

- `move_character` moves it at a velocity, sliding along walls, climbing steps and sticking to the floor going down. It
  returns a `CharacterControllerState`: feet, `GroundState` and materials.
- A character created on another's feet moves on bit for bit as that one, so a save needs no Jolt state.
- `reshape_character` changes its height for crouching and standing up, unless the new capsule does not fit.

## Obstacles

An obstacle is a solid body of an `ObstacleShape`: `ObstaclePart`s (boxes, spheres, cylinders and capsules) joined into
one compound that every obstacle of the form shares.

- `create_obstacle` places one, `Static` for a prop or `Kinematic` for a creature's body that `place_obstacle` moves
  each step; `remove_obstacle` removes it.
- Characters collide with obstacles, stand on them and climb them as they do level faces. A character standing on one
  has no ground material.
- A character passes through the obstacle in its `own_obstacle` setting, which is its own body.

## Falling bodies

- A `FallingBody` is loose and rigid: an `ObstacleShape` with a mass, such as an item dropped on the ground.
- A `RagdollShape` is a body that falls limp: `RagdollPart`s, each hanging from an earlier one within its `JointRange`s,
  built once and shared by every body of the form.

The world keeps neither. `step_bodies` and `step_ragdolls` take bodies as `RigidBodyState`s and write their new states
back. The two kinds never meet. Loose bodies, thin as a gun, take smaller steps and may sink less into each other than
limbs may (`FallSolver`). Bodies near enough to touch fall together in a temporary world with the level and the
`StillBody`s near them, and these worlds step in parallel on the caller's pool. The states are the whole of a fall, so
it continues from a copy of them bit for bit, on any number of threads.

## Native library

`oxijolt` builds without its `prebuilt` feature, so the build never downloads. `cargo make fetch-sdks`
(`cli/sdks/fetch.mjs`) places oxijolt 1.6.0's release archive for this machine, Windows or Apple silicon, pinned by its
hash, in `.sdks/jolt`, and `JOLTC_LIB_DIR` in `.cargo/config.toml` points the build there. The archive's manifest must
match `oxijolt`'s features (`debug-renderer`); the Windows build needs AVX2 and FMA. The Linux CI job skips the crate,
since no Linux archive is fetched.

## Checks

Run `cargo test --locked -p xrf-physics` from the repository root.
