# xrf-game-animation

The motion each creature plays, chosen in the game loop (`xrf-game-loop`'s `LoopSystem`) as recorded state, so
presentation draws it and a hit tests the creature's bones where they stand on the same tick of every run.

- **`CreatureMotions`** keeps a `CreatureMotion` per online stalker and monster whose section walks (`CreatureGaits`,
  built from the sections' walking and running speeds as a game starts): its `CreatureKind`, its `CreatureCycle` (idle,
  walk or run), the tick it began on, its rate, and how far it had played when the rate last changed. Stepped after
  every system that moves creatures.
- **The speed** is measured in the level's plane from where the creature stood at the last step; one newly online or
  placed (the registry's teleport count changed) stands for that step.
- **The cycle:** idle below 0.1 m/s (wider than X-Ray's `EPS_L`, since a creature settling on the ground creeps between
  two ticks), walking below the midpoint of the walking and running speeds, else running. A stalker plays at rate 1; a
  monster at its speed over its section's, plus 0.5 under 0.5 (`CControlAnimationBase::update_anim_speed`).
- **Time:** a new cycle begins on its step's tick; a new rate keeps how far the cycle has played. `get_played` gives
  the cycle's seconds at rate 1 on any tick, counted in `f64` from the last change of rate.
- **The motions** a cycle names come from `CreatureKind::get_motions`, one a partition: a stalker's legs, torso and
  head, unarmed and at ease (`stalker_animation_names.cpp`), a monster's whole body in its stand chain.
- **Death:** a creature whose health is at or below 0 begins `CreatureCycle::Death` at rate 1 on the tick it is first
  seen dead, and keeps it until it lives again. The motion is drawn evenly from its section's `random_death_animations`
  (`CreatureDeathMotions`, domain `animation.death`, keyed by the creature and tick), as `rnd_motion::motion` draws;
  a section naming none falls by its kind's own: a stalker `norm_death_0`, a monster `stand_die_0`, else
  `death_init` where its visual lacks it. Anomaly's death motions stop at their end (`esmStopAtEnd`), so the last
  frame is the corpse's pose for presentation and hits alike; one without the flag would loop. Monolith's hit-type motions (`kill_burst`, `kill_headshot`, ...) and
  its ragdoll are not modelled; a creature online already dead plays its fall once.
- **`CreatureHitBoxes`** keeps the bone shapes of a creature's skeleton a shot can strike (`HitBox`: a bone, its
  `SkeletonBoneShape`, its game material), from the skeleton's bone records, leaving out a bone without a shape or
  marked `sfNoPickable`. `pose` samples the skeleton on demand at a motion's played time, one clip a partition and no
  blend, and returns each box's bone in engine-space world terms where the creature stands and faces. A motion the
  skeleton lacks leaves its bones bound, a death motion first trying its fallback. `get_reach` is how far its bind
  pose stands a shape from the creature's place, a broad test before posing. `get_bone_name` names a struck bone and
  `get_user_data` gives the visual's user data.
- **Ray casts** are `CCF_Skeleton::_RayQuery`'s, unculled: `cast_ray` gives each box a ray meets nearer than its range.
  A box is picked in its own space (`Fbox::Pick2`) and met at once from inside; a sphere or cylinder from inside is met
  where the ray leaves it. A box whose transform cannot be inverted is met by nothing; a shape of an unknown type
  never.

Every table is digested; the gaits and death motions are read once and shared. Rows of objects released or taken
offline go in `apply_deferred`.

The crate depends on the loop, the object registry, `xrf-spawn`'s classes and the skeleton readers (`xrf-ogf`,
`xrf-skeleton`, `xrf-visual`'s `AnimatedSkeleton`), never on another system.

## Checks

Run `cargo test --locked -p xrf-game-animation` from the repository root.
