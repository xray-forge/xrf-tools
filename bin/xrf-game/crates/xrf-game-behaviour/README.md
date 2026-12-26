# xrf-game-behaviour

Records what creatures perceive and decides what they do.

A controller reads the world through the stores it receives and answers two kinds of ask, both rows from
[xrf-game-contract](../xrf-game-contract/README.md):

- `CreatureIntent` holds what goes on: how to move, the heading and the aim. The game state writes it whole each tick,
  asking each controller for its part, so nothing asked before lingers in it.
- `CreatureRequests` holds one-shot commands, each consumed once, which a controller writes itself.

The crate sits below the game state and cannot reach `GameState`. A step reads and changes only what the state's think
and perceive phases pass to it. It may read other systems' rows, such as an `Inventory`, but no system depends on it.

## Attack

- `AttackOrder` tells a creature to attack: its target, the tick the order was given and the last leap made under it.
  The game state stores and saves the orders. Its attack command adds or removes an order, and gives an attacker that is
  no monster firearms.
- `AttackController` is a fixed controller in place of a decision layer and keeps no state. Each tick, for every order
  whose attacker and target are alive, a monster attacks as below. Any other pulls the trigger every `PERIOD` (50) ticks
  from the order's tick and releases it the next tick. When the magazine in hand is empty, it reloads instead. It ends
  the order once either is dead or gone. However an order ends, `AttackController::release_trigger` lets the trigger go,
  so an automatic weapon never fires on.
- `AttackController::find_aim` answers where an attacker aims now: from its eye (1.6 m) at the target's chest (1.3 m).
  It also turns to that point, whatever way it walks. An order taken back takes the aim with it.

### Monsters

A `creature_attack` definition ([xrf-game-definition](../xrf-game-definition/README.md)) says how the creatures naming
it attack with their bodies. A creature that names none attacks with a firearm.

```ltx
[creature.dog_normal]
attack = dog

[creature_attack.dog.strikes]
1.hit.power = 0.2
1.hit.impulse = 100
1.hit.direction = 0, 1, 4
1.reach.distance = 2

[creature_attack.dog.jump]
delay = 3
max_distance = 7
max_angle = 0.5
strike_distance = 2
hit.power = 0.2
hit.impulse = 100
hit.direction = 0, 1, 4
```

- **Strikes.** Once a `PERIOD` a monster lands the first of its strikes that reaches its target, each having its turn. A
  strike with `is_running`, such as a boar's charge, lands only from a monster on the run (`AttackGait`).
- **Leaps.** One with a `jump` leaps (`CControlJump`) when no strike reaches: at a target within its
  distances, height and angle, with a free way there, once the delay has passed. In the air it strikes once, as it
  passes its target.

The hits go to the state's hit channel and a leap to `CreatureRequests`. `AttackBodies`, which the state answers, says
how a body goes and whether it can leap. The controller does not chase: a monster out of reach stands and turns.

## Hit reaction

`HitReaction::find` reads the last hit a creature remembers: for half a second it stands, turned to where its striker
stood, and then goes on as before. Each hit begins the half second anew, so steady fire holds it in place. It keeps no
row, so a save in the middle of one goes on with it.

## Stagger

`Staggers::step` wears creatures down by the hits they take and has them stagger, as X-Ray's
`CCustomMonster::update_critical_wounded` does. Each hit adds its power to the creature's `Stagger` row, and
`recovery` takes some off a second. At `threshold` the creature stops for a motion
chosen by the bone struck, one of those its visual has. A hit on no bone, as a blast's or a bite's, counts as one on
the torso, where X-Ray counts its power but never has it stagger. Meanwhile the creature neither walks, strikes nor
fires, and is worn no further.

A `creature_stagger` definition says how hits wear down the creatures naming it. A creature that names none never
staggers.

```ltx
[creature.dog_normal]
stagger = dog

[creature_stagger.dog]
threshold = 0.3

[creature_stagger.dog.parts]
1.bones = bip01_head, bip01_neck
1.motion = critical_hit_head_0
2.bones = bip01_spine, bip01_pelvis
2.motion = critical_hit_torso_0
```

A part's `motion` is a motion's name or the start of several: `norm_critical_hit_head_` finds
`norm_critical_hit_head_0` to `norm_critical_hit_head_3`. A bone in two parts is a failure.

A creature off its feet or staggering is `AttackGait::Helpless` to the attack controller.

## Perception

`CreatureMemory` holds what a creature remembers as `Stimulus` facts: the subject, the `Sense`, the tick, the subject's
position at that tick, and the strength. It keeps one stimulus per subject and sense, and each sound kind is a separate
sense, so a footstep never replaces a shot.

- A newer stimulus replaces an older one. Within one tick, the stronger one stays.
- Memory makes no judgements. Its reader decides who is an enemy and how old a fact may be.
- The game state stores, saves and digests the memories. A creature gets a row with its first stimulus and loses it
  when it dies or goes offline. The player never has one.
- The inspector panel shows memories, and `game_read` `object` returns them as `memory`, newest first.

`Perception::step` turns the tick's hits and sounds into stimuli. It runs after the scripts that can still kill and
before the tick's channels are cleared. It works out everything each creature heard before it stores any of it.

### Hits

Hits follow the X-Ray `CHitMemoryManager`. The strength is the hit's power after the before-hit guards, regardless of
how much health it took. A creature does not remember a hit it dealt itself, such as a fall, or a hit with no creature
behind it. It does remember a striker that has died since.

### Sounds

Sounds come from the tick's sound cues. The maker must be a creature. Every living online creature except the player
and the maker hears a cue within its range times its volume, with volume capped at 1. The strength is
`(1 - distance / range) * volume`, then weighed by the listener's `CreatureHearing`:

- Nothing past its `max_distance` is heard.
- The strength is multiplied by the factor of what made the sound: `weapon`, `item`, `creature` or `world`. A draw or
  holster takes both `weapon` and `item`. Where `is_shot_whole` is set, a shot comes at full strength instead.
- A sound at the `threshold` or above is remembered.

Walls do not muffle sound, and friends are not excluded.

### Definitions

A `creature_perception` definition ([xrf-game-definition](../xrf-game-definition/README.md)) says what the creatures
naming it notice and remember. A creature that names none notices nothing.

```ltx
[creature.dog_normal]
perception = dog

[creature_perception.dog.hearing]
threshold = 0.04
max_distance = 100
is_shot_whole = true

[creature_perception.dog.memory]
hits = 32
sounds = 32
```

- `memory` caps the creatures whose hits it remembers, and all the sounds it remembers together. At a cap, the oldest
  stimulus counted toward it is dropped.
- X-Ray hears in two ways, both written with these fields. A stalker weighs each family of sounds; a monster hears to a
  distance, and any shot whole.

## Checks

Run `cargo test --locked -p xrf-game-behaviour` from the repository root for the memory, hearing, strike and stagger
tests. The attack controller and a creature remembering the player's shot are tested through the full state step with
real weapons and bullets. Run `cargo test --locked -p xrf-game-state` for those.
