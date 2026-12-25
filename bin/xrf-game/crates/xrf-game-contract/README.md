# xrf-game-contract

Defines the rows, messages and commands that game systems exchange, so systems depend on these types instead of on each
other. The crate holds data only and runs no system.

## What belongs here

A type belongs here when it is a row, message or command that one crate writes and another reads, and at least two
crates outside this one name it. It carries its fields, constructors, reads of its own fields and invariants of its own
state, and nothing else.

These never belong here:

- a config or the code that reads it;
- a store, a group of stores, a system or its context;
- a hook;
- a call trait, which belongs to the crate that calls it;
- presentation text;
- a type that only one crate names.

The kind of a definition two systems name is a marker here, `EffectKind` and `ItemKind`, while the type its definitions
read into stays with the system that reads it.

Normal dependencies are limited to `xrf-game-objects` for ids, `xrf-game-archive` for the paths the `Archived` derive
writes, `xrf-game-definition` for the kinds, `xrf-math` and `serde`. The crate never depends on `xrf-game-world`,
`xrf-game-loop`, `xrf-game-config`, `xrf-game-hooks` or any system crate. Like `xrf-game-attributes`, it is a vocabulary
crate, and no vocabulary crate depends on another.

## Intent

- `CreatureIntent` holds what a creature's controller asks of its body each tick: a `MoveInput`, the heading to face
  and where to aim the firearm. Player input and AI controllers write it the same way. The body's
  systems read it and never write it.
- `MoveInput` is how to move: `Keys`, a `MovementInputState` the body's own rules turn into motion, or `Velocity`,
  worked out by an AI already.
- `CreatureRequests` holds one-shot requests: use-key presses, firearm commands, items to use and a launch off the
  ground, each list in the order given. The system that acts on a part consumes all of it at its next step. A creature
  with no requests has no row.
- `MovementInputState` holds the `MovementAction`s held, the count of sprint toggle presses and the toggled lean.
  Whether sprinting is on belongs to the body, as with vanilla `g_sprint_toggle on`. The lean works like
  `g_lookout_toggle`: a press leans that way or stands up, and releasing every key keeps it.
  - `apply` takes a `MovementInputKind`: a press or release, a lean toggle, or every key released.
  - `get_lean` returns the requested `MovementLean`, or none when both sides are requested at once.
- `MovementHeading` is a yaw and pitch in engine space, in radians, with no roll. `of` returns a direction's heading,
  `of_angles` and `turn_angles` read and turn an object record's angles, whose yaw has the opposite sign, `turned` turns
  it with pitch clamped short of vertical, and `get_rotation` returns its rotation.
- `WeaponCommand` is a request to the firearm in hand: press or release the trigger or sights, reload, switch to the
  next ammo type, or switch to the next or previous fire mode.

## Movement

- `MovementCapabilities` says what a creature's body may do in a step: move at all, run, sprint and jump. Movement
  obeys it. The composition builds it from what limits the body, such as stamina. The default permits all four, so a
  mover without a stamina row never tires.
- `StaminaExertion` reports what a body did over a tick that costs stamina, from movement to vitals. It holds the
  `StaminaActivity` over the tick's game seconds (X-Ray `ConditionWalk` and `ConditionStand`) and whether the body
  jumped (`ConditionJump`). `of_creature` returns a tick of standing over no game time, which costs nothing.
- `StaminaActivity` is standing, walking with accelerate held, running or sprinting. Standing also covers being in the
  air and anything else not on foot.

## View

- `PlayerLens` holds the vertical field of view (`FIELD_OF_VIEW`, 67.5 degrees) and the near-plane distance (`NEAR`,
  0.2 m). Presentation draws through it, and movement shortens a lean by it, so the two always agree.

## Combat

- `Shot` is a round leaving a barrel, as the X-Ray `CShootingObject::FireBullet` receives it. It holds everything a
  shot needs to fly:
  - the weapon, the shooter and the ammo section;
  - the aim (`ShotAim`), an origin and direction in engine space taken from the holder's eye;
  - the dispersion its pellets draw from;
  - each pellet's speed, power, impulse, range and piercing, with the round's factors applied;
  - the weapon's chance to hit the player from far away.
- `Hit` is damage a creature takes, as the X-Ray `SHit`. It names the target, the object that caused it, the weapon if
  any, the bone hit (none when no bone), the hit kind, the power, the armour piercing, and the direction and impulse
  it pushes with.
- `ViewState` is the extra turn that recoil gives a creature's view beyond its controller's heading. It is game state,
  so a kick changes aim without presentation. Presentation only interpolates it between ticks.
- `HitKind` lists the X-Ray hit types in engine order. Each kind names the immunity that weakens it and the outfit
  protection against it. It also says whether the kind scales by bone, opens wounds and harms at all.

## Rules

- `Difficulty` is the game difficulty, novice to master (`ESingleGameDifficulty`). The state saves it among its
  game-wide rules. Weapons read it for the hit power of the player's shots; everyone else's shots use master power.
  Death reads it for the counts of a stalker's drops. `get_index` numbers it as the engine and `drop_manager.ltx` do.

## Sound

- `SoundCue` is a sound the game decided an object makes. Creatures nearby hear it the same tick, and presentation
  plays it. It names its kind, the sound path relative to `sounds\`, the object making it, its position in engine
  space and its volume relative to the sound's own. Any system can emit cues without depending on the sound system.
- `SoundKind` says what a sound is, as the X-Ray `ESoundTypes`: a step, a collision, a firearm draw, holster, shot,
  empty click or reload, or an item use. The maker sets it, and each reader interprets it. Presentation routes and
  scales the cue by it.

## Checks

Run `cargo test --locked -p xrf-game-contract` from the repository root.
