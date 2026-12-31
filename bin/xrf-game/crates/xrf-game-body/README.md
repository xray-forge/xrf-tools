# xrf-game-body

Creature bodies as game state: the bone shapes a shot can hit, read once per visual and posed on demand from the motion
the loop chose. A hit therefore tests a creature where it stands on the same tick of every run, whether it was spawned
at the start or during play.

## Parts

- **`CreatureBodies`** is a loop system that keeps a `CreatureBody` row per online creature: the visual its record names
  and that visual's `BodyModel`. Each step it adds rows for new online creatures and replaces rows whose visual changed.
  A creature with no visual, or whose skeleton fails to read, gets its reason logged as a warning and kept in
  `get_missing`. Rows of released or offline creatures are dropped.
- **`BodyModelCache`** reads each visual's skeleton once and keeps the result, or the error. `prefetch` reads many in
  parallel when a game opens, `read_ahead` starts reads for creatures about to come online, and a creature that needs
  one before its read finishes reads it at once. It also maps bone materials to game material ids (`NO_MATERIAL` when
  unknown). It is static data and never saved.
- **`BodyModel`** is one visual's hit boxes, as X-Ray's `CCF_Skeleton`: each bone with a shape and a game material,
  skipping bones that have no shape or ignore rays. It also keeps the bind-pose bounds (a quick test before
  posing) and bone names. `pose` places each box in world space where the creature stands.
- **`PoseSampler`** poses bones: it finds each clip by name or fallback, times it by how far the motion has played,
  loops or holds it, and plays one clip per body part with no blending. Bones without a clip stay at their bind pose.
- **`BodyRagdoll`** is the body of a creature that falls limp. Each jointed bone is a part with the shapes and mass of
  the bones welded to it, and with the joint limits of the visual. `pose` places every bone by its part, and takes the
  hands and face from a held pose. `fit` measures how near a lying body is to a pose, and `blend` moves from one pose to
  another. A skeleton without bones, or one the physics refuses, has no ragdoll, and its creatures never fall limp.

## Ray casts

`cast_ray` returns every box a ray meets within its range, as X-Ray's `_RayQuery` does, without culling:

- a box is tested in its own space, and a ray starting inside it hits at once;
- a ray starting inside a sphere or cylinder hits where it leaves;
- a box whose transform cannot be inverted is never hit.

`sweep_sphere` returns the first face that a moving ball touches, with its normal, as thrown things bounce off it. It
grows each shape by the ball's radius, keeping its edges sharp. A shape that holds the ball's centre does not count, so
what is inside a body leaves it.

The crate depends on the loop, the object registry, the world's stores, skeletons (`xrf-skeleton`) and what
plays them (`xrf-visual`), never on another system.

## Checks

Run `cargo test --locked -p xrf-game-body` from the repository root.
