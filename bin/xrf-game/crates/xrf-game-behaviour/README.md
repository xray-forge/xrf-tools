# xrf-game-behaviour

Records what creatures perceive and decides what they do.

A controller reads the world through the stores it receives and writes two kinds of row from
[xrf-game-contract](../xrf-game-contract/README.md):

- `CreatureIntent` holds continuous input: movement, heading and aim. The game state writes it whole each tick from the
  parts of each controller, so no earlier input remains.
- `CreatureRequests` holds one-shot commands, each consumed once, which a controller writes itself.

A step reads and changes only what the think and perceive phases of the game state pass to it. It may read other
systems' rows, such as an `Inventory`, but no system depends on this crate.

## Attack

- `AttackOrder` orders a creature to attack a target, from the tick it was given. The game state saves the orders. Its
  attack command adds or removes one, and gives firearms to an attacker that is not a monster.
- `AttackController` is a fixed controller, used until there is a decision layer. It keeps no state. A monster attacks
  as described below. Any other attacker presses the trigger every `PERIOD` (50) ticks from the order's tick and
  releases it on the next tick, or reloads when the magazine in hand is empty. With no firearm in hand, it takes out
  the most expensive one it carries instead, so it draws another when it loses one. Without any it does nothing: it
  neither strikes with a knife nor throws a grenade.
- An order ends when its attacker or target is dead or gone. Every end of an order must call
  `AttackController::release_trigger`, or an automatic weapon would keep firing.
- `AttackController::find_aim` returns the current aim, from the attacker's eye (1.6 m) at the target's chest (1.3 m).
  The attacker also turns to that point, even while it walks another way.

### Monsters

A `creature_attack` definition ([xrf-game-definition](../xrf-game-definition/README.md)) describes the body attacks of
the creatures that name it. A creature that names none attacks with a firearm.

```ltx
[creature.dog_normal]
type = monster
attack = dog

[creature_attack.dog.strikes]
1.hit.damage_type = cut
1.hit.power = 0.2
1.hit.impulse = 100
1.hit.direction = 0, 1, 4
1.reach.distance = 2

[creature_attack.dog.jump]
delay = 3
max_distance = 7
max_angle = 0.5
strike_distance = 2
hit.damage_type = cut
hit.power = 0.2
hit.impulse = 100
hit.direction = 0, 1, 4
```

- **Hits and reaches** are those of a strike with a weapon too (`StrikeHit` and `StrikeReach` of
  [xrf-game-contract](../xrf-game-contract/README.md)). A monster's reach is measured from its feet to its target's, by
  the way it faces, and it strikes the target it attacks alone. `damage_type` is required: the type of damage that the
  strike deals.
- **Strikes.** Once a `PERIOD` a monster lands the first of its strikes that reaches the target, starting one strike
  later each time. A strike with `is_running`, such as a boar's charge, needs a running monster (`AttackGait`).
- **Leaps.** When no strike reaches, a monster with a `jump` leaps (`CControlJump`) at a target within its distances,
  height and angle, if the way is free and the delay has passed. It strikes once in the air, as it passes the target.

The hits go to the state's hit channel and a leap to `CreatureRequests`. The game state implements `AttackBodies`, which
returns a body's movement state and its possible leap. The controller does not chase: a monster out of reach stands and
turns.

## Hit reaction

`HitReaction::find` reads the last hit a creature remembers. For half a second the creature stands and faces the place
its attacker stood at. Each hit restarts the half second, so steady fire holds it in place. The reaction has no row and
continues after a load.

## Stagger

`Staggers::step` staggers creatures after enough hits, as X-Ray's `CCustomMonster::update_critical_wounded` does. Each
hit adds its power to the creature's `Stagger` row, and `recovery` removes some each second. At `threshold` the creature
stops for a motion chosen by the bone that was hit, from those its visual has. A hit on no bone, such as a blast or a
bite, counts as one on the torso; X-Ray adds its power but never staggers from it. While it staggers, the creature does
not walk, strike or fire (`AttackGait::Helpless`), and hits add nothing.

A `creature_stagger` definition sets this for the creatures that name it. A creature that names none never staggers.

```ltx
[creature.dog_normal]
type = monster
stagger = dog

[creature_stagger.dog]
threshold = 0.3

[creature_stagger.dog.parts]
1 = { bones = [bip01_head, bip01_neck], motion = critical_hit_head_0 }
2.bones = bip01_spine, bip01_pelvis
2.motion = critical_hit_torso_0
```

A part's `motion` is a motion's name or the start of several: `norm_critical_hit_head_` finds `norm_critical_hit_head_0`
to `norm_critical_hit_head_3`. A part may name [zones of the body](../xrf-game-health/README.md#body-zones) for its
bones, as `zones = [head]`. A bone in two parts is a failure.

## Perception

`CreatureMemory` holds what a creature remembers as `Stimulus` facts: the subject, the `Sense`, the tick, the subject's
position at that tick, and the strength. It keeps one stimulus per subject and sense, and each sound kind is a separate
sense, so a footstep never replaces a shot.

- A newer stimulus replaces an older one. Within one tick, the stronger one stays.
- Memory holds only facts. Its reader decides who is an enemy and how old a fact may be.
- The game state stores, saves and digests the memories. A creature gets a row with its first stimulus and loses it when
  it dies or goes offline. The player never has one.
- The inspector panel shows memories, and `game_read` `object` returns them as `memory`, newest first.

`Perception::step` turns the tick's hits and sounds into stimuli. It runs after the scripts that can still kill and
before the tick's channels are cleared. It evaluates every sound before it stores any.

### Hits

Hits follow the X-Ray `CHitMemoryManager`. The strength is the hit's power after the before-hit guards, regardless of
how much health it took. A creature does not remember a hit by itself, such as a fall, or by no creature. It does
remember an attacker that has died since.

### Sounds

Sounds come from the tick's sound cues. The maker must be a creature. Every living online creature except the player and
the maker hears a cue within its range times its volume, with volume capped at 1. The strength is
`(1 - distance / range) * volume`, then weighed by the listener's `CreatureHearing`:

- Nothing beyond its `max_distance` is heard.
- The strength is multiplied by the factor for the source of the sound: `weapon`, `item`, `creature` or `world`. A draw
  or holster takes both `weapon` and `item`, and an explosion takes `weapon`. With `is_shot_whole`, a shot or an
  explosion has full strength instead.
- A sound at the `threshold` or above is remembered, with the place of its maker. An explosion is remembered where it
  went off.

Walls do not muffle sound, and the sounds of friends are heard too.

### Definitions

A `creature_perception` definition ([xrf-game-definition](../xrf-game-definition/README.md)) sets what the creatures
that name it notice and remember. A creature that names none notices nothing.

```ltx
[creature.dog_normal]
type = monster
perception = dog

[creature_perception.dog.hearing]
threshold = 0.04
max_distance = 100
is_shot_whole = true

[creature_perception.dog.memory]
hits = 32
sounds = 32
```

- `memory` limits the creatures whose hits are remembered, and all remembered sounds together. At a limit, the oldest
  stimulus counted toward it is dropped.
- These fields express both kinds of X-Ray hearing. A stalker weighs each family of sounds. A monster hears up to a
  distance, and any shot or explosion at full strength.

## Checks

Run `cargo test --locked -p xrf-game-behaviour` from the repository root for the memory, hearing, strike and stagger
tests. The attack controller and a creature remembering the player's shot are tested through the full state step with
real weapons and bullets. Run `cargo test --locked -p xrf-game-state` for those.
