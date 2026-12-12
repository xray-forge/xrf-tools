# xrf-game-body

Creatures' bodies as game state: the bone shapes a shot can strike, read once per visual from the game's files and
posed on demand at the motion the loop recorded, so a hit tests a creature where it stands on the same tick of every
run, whether it was placed at the start or spawned in play.

- **`CreatureBodies`** (`xrf-game-loop`'s `LoopSystem`) keeps a `CreatureBody` row per online creature in a
  `Store`: the visual its record names (`ObjectRegistry::get_visuals`) and that visual's `HitBoxSet`. Each step gives
  one to every online creature without, in id order, and a new one to a creature whose visual changed. A creature
  naming no visual, or whose visual's skeleton does not read, has its reason kept in `get_missing` and said at warning
  level instead. Rows of creatures released or taken offline go in `apply_deferred`. Only visual names and reasons are
  digested.
- **`HitBoxCache`** reads a visual's skeleton through a `SkeletonSource` once (`xrf-job`'s `ReadAhead`) and keeps
  the set, or the error, for the game: `prefetch` reads many at once on the thread pool as a game opens, `read_ahead`
  starts reads on the game's pool for creatures soon online, and a creature needing one not yet ended reads it at
  once. It also
  names bone materials by game material id (`NO_MATERIAL` for one the library lacks). The game keeps it with its other
  static data, never digested.
- **`HitBoxSet`** is one visual's `CCF_Skeleton`: its `HitBox`es (a bone, its `SkeletonBoneShape`, its game material),
  leaving out a bone without a shape or marked `sfNoPickable`; its reach in the bind pose, the broad test a ray passes
  before posing; its bone names and the visual's user data. `pose` stands each box's bone in engine-space world terms
  where the creature stands and faces.
- **`PoseSampler`** is the game's posing rule: each `PoseClip` found by name or its fallback, timed by how far the
  motion played at rate 1 times the clip's speed, wrapped as it loops or holds, one clip a partition and no blend. A
  bone no clip drives stands at its bind. It returns every bone in engine-space model terms.
- **Ray casts** are `CCF_Skeleton::_RayQuery`'s, unculled: `cast_ray` gives each box a ray meets nearer than its range.
  A box is picked in its own space (`Fbox::Pick2`) and met at once from inside; a sphere or cylinder from inside is met
  where the ray leaves it. A box whose transform cannot be inverted is met by nothing; a shape of an unknown type
  never.

The crate depends on the loop, the object registry, the game world's stores and the skeleton readers
(`xrf-skeleton`, `xrf-visual`'s `AnimatedSkeleton`), never on another system.

## Checks

Run `cargo test --locked -p xrf-game-body` from the repository root.
