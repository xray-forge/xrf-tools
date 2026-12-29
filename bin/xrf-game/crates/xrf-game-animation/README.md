# xrf-game-animation

Chooses the motion each creature plays. The choice runs in the game loop and is saved, so presentation and hits use the
same motion at the same tick of every run.

The crate keeps no state. Rows live in the game world's `AnimationStores`; gaits and death motions live in an
`AnimationConfig` read once per game.

## Cycles

`CreatureMotions::step` runs after every system that moves creatures. It writes a `CreatureMotion` row for each online
stalker and monster that can walk: its kind, its cycle (idle, walk or run), the tick the cycle began, its playback rate,
and how far it had played when the rate last changed.

- **Speed** is the horizontal speed at which another system moved the creature over the step, from
  `CreatureMotionsContext::find_speed`. A teleport does not count.
- **Cycle:** idle below 0.1 m/s, walk below the midpoint of the creature's walking and running speeds, run above it. The
  idle threshold is wider than X-Ray's, because a creature settling on the ground creeps between ticks.
- **Rate:** a stalker always plays at rate 1. A monster plays at its speed divided by its creature's speed, plus 0.5
  when that is under 0.5, as X-Ray does.
- **Time:** a new cycle starts on its step's tick; a new rate keeps how far the cycle has played. `get_played` gives the
  cycle's time at rate 1 on any tick.
- **Motions** come from `CreatureKind::get_motions`, one per body part: a stalker's legs, torso and head (unarmed and
  relaxed), or a monster's whole body.

## Death

A creature at or below 0 health starts `CreatureCycle::Death` on the tick it is first seen dead, and keeps it until it
lives again.

- The motion is drawn from the `random_death_animations` of the entity's config section, keyed by the creature and tick.
- One naming none uses its kind's default: `norm_death_0` for a stalker, `stand_die_0` for a monster, else `death_init`
  if the visual lacks those.
- Death motions stop at their last frame, which becomes the corpse's pose for drawing and for hits alike.
- A creature that comes online already dead plays its fall once.

Not modelled: hit-specific death motions (`kill_burst`, `kill_headshot`, ...).

## Leads

Another system may set a creature's motion with a `MotionLead`: hold its pose while its body falls limp, stand, or play
a named stagger motion from its start. A lead comes before both the cycle by speed and the death motion. A dead creature
with a ragdoll therefore holds its last pose, and only one without a ragdoll plays its death motion.

## Lifecycle

`AnimationStores::forget` drops the rows of objects released or taken offline, keeping a corpse's death motion aside
until it returns. [xrf-game-body](../xrf-game-body/README.md) poses a creature's bones from the motion chosen here.

The crate depends on the loop, the object registry, the world's stores and the creature types of `xrf-game-contract`,
never on another system.

## Checks

Run `cargo test --locked -p xrf-game-animation` from the repository root.
