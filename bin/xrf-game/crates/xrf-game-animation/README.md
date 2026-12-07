# xrf-game-animation

The motion each creature plays, chosen in the game loop as recorded state, so presentation draws it and a hit tests
the creature's bones where they stand on the same tick of every run. The crate keeps no state: the rows live in the
game world's `AnimationStores`, and the gaits and death motions in an `AnimationConfig` the game reads once.

- **`CreatureMotions::step`** writes a `CreatureMotion` row per online stalker and monster whose section walks
  (`CreatureGaits`, built from the sections' walking and running speeds as a game starts): its `CreatureKind`, its
  `CreatureCycle` (idle, walk or run), the tick it began on, its rate, and how far it had played when the rate last
  changed. Stepped after every system that moves creatures.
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

Every store is digested with the world. `AnimationStores::forget` drops the rows of objects released or taken
offline, moving a corpse's death motion aside until it comes back. `xrf-game-body` poses a creature's bones at the motion recorded here.

The crate depends on the loop, the object registry, the world's stores and `xrf-spawn`'s classes, never on another
system.

## Checks

Run `cargo test --locked -p xrf-game-animation` from the repository root.
