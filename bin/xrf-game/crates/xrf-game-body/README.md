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
  skipping bones without a shape or marked `sfNoPickable`. It also keeps the bind-pose bounds (a quick test before
  posing), bone names and the visual's user data. `pose` places each box in world space where the creature stands.
- **`PoseSampler`** poses bones: it finds each clip by name or fallback, times it by how far the motion has played,
  loops or holds it, and plays one clip per body part with no blending. Bones no clip drives stay at their bind pose.

- **`BodyRagdoll`** is one visual's form as it falls limp: a part for each jointed bone, holding the shapes and mass of
  the bones that hang rigidly from it, with the joint limits the visual stores. `pose` stands every bone by where the
  parts are, the hands and face by the pose they are held in. `fit` tells how near a lying body is to a pose, and
  `blend` goes from one pose to another. A visual without joints has none, and its creatures never fall limp.

## Ray casts

`cast_ray` returns every box a ray meets within its range, as X-Ray's `_RayQuery` does, without culling:

- a box is tested in its own space, and a ray starting inside it hits at once;
- a ray starting inside a sphere or cylinder hits where it leaves;
- a box whose transform cannot be inverted, or a shape of unknown type, is never hit.

The crate depends on the loop, the object registry, the world's stores and the skeleton readers (`xrf-skeleton`,
`xrf-visual`), never on another system.

## Checks

Run `cargo test --locked -p xrf-game-body` from the repository root.
