# xrf-game-behaviour

Records what creatures perceive and decides what they do.

A controller reads the world through the stores it receives and writes two rows from
[xrf-game-contract](../xrf-game-contract/README.md) for each creature body:

- `CreatureIntent` holds continuous input: movement keys, heading and aim.
- `CreatureRequests` holds one-shot commands, each consumed once.

The crate sits below the game state and cannot reach `GameState`. A step reads and changes only what the state's think
and perceive phases pass to it. It may read other systems' rows, such as an `Inventory`, but no system depends on it.

## Attack

- `AttackOrder` tells a creature to attack: its target and the tick the order was given. The game state stores and
  saves the orders. Its attack command adds or removes an order and gives the attacker firearms.
- `AttackController` is a fixed controller in place of a decision layer and keeps no state. Each tick, for every order
  whose attacker and target are alive, it aims from the attacker's eye (1.6 m) at the target's chest (1.3 m). Every
  `PERIOD` (50) ticks from the order's tick it pulls the trigger and releases it the next tick. When the magazine in
  hand is empty, it reloads instead.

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
`(1 - distance / range) * volume`, then weighed by the listener's section:

- A stalker multiplies it by the factor of each family the sound belongs to: `weapon`, `item`, `npc` or `world`. The
  factors come from the section that `sound_perceive_section` names. A draw or holster counts as both `weapon` and
  `item`. The stalker keeps the sound at `sound_threshold` or above.
- A monster is a section that names `SoundThreshold`. It ignores sounds beyond `max_hear_dist`, hears a shot at full
  strength, and keeps the sound at `SoundThreshold` or above.

Walls do not muffle sound, and friends are not excluded.

### Configs

`PerceptionConfigs` reads each section's hearing and memory caps once from the system config:

- `DynamicHitCount` caps the hits remembered.
- `DynamicSoundsCount` caps all sounds remembered together.
- A section that names neither, as monsters do, remembers 32 of each.

At a cap, the oldest stimulus counted toward it is dropped.

## Checks

Run `cargo test --locked -p xrf-game-behaviour` from the repository root for the memory and config tests. The attack
controller and a creature remembering the player's shot are tested through the full state step with real weapons and
bullets. Run `cargo test --locked -p xrf-game-state` for those.
