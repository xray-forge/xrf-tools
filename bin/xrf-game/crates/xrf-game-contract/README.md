# xrf-game-contract

Defines the rows, messages and commands that game systems exchange, so systems depend on these types instead of on each
other. The crate holds data only and runs no system.

## What belongs here

A type belongs here when it is a row, message or command that one crate writes and another reads, and at least two
crates outside this one name it. It has only its fields, constructors, reads of its fields and invariants of its state.

These never belong here:

- a config or the code that reads it;
- a store, a group of stores, a system or its context;
- a hook;
- a call trait, which belongs to the crate that calls it;
- presentation text;
- a type that only one crate names.

`EffectKind`, `ItemKind` and `DamageTypeKind` are markers for definition kinds that two systems refer to. The type their
definitions read into stays in the system that reads it. `EntityKind` marks a reference to an entity, and
`EntityReferences` tells which entities name each definition of one kind, so a system keys its table by entity.

## Body zones

- `BodyZones` holds the zones of a body that a tree defines, such as its head: a name for bones that armour, hit scales
  and staggers list. It is here because health and behaviour both read definitions that name zones.
- `BodyZones::fill` adds the bones of the zones to each `BoneGroup` of a definition while it loads, and reports a bone
  that two groups cover. So a hit looks up a bone alone, and no system asks for a zone while the game runs. The tools
  name the zones of a bone by `list_of_bone`.

## Creatures

- `CreatureType` is what a creature is: the actor, a stalker, a monster, a critter or a phantom. Its definition gives
  it, and each system chooses its own rules by it: the motions that animate the body, who keeps an inventory, whose rank
  weakens hits, which hit guard a script may replace.
- `CreatureTypes` holds the type of each creature by entity. The game state reads it once and shares it with the
  systems, so all of them agree on what an object is.

Normal dependencies are limited to `xrf-game-objects` for ids, `xrf-game-serialization` for the paths the
`StateSerialize` derive writes, `xrf-game-definition` for the kinds and `CreatureType`, `xrf-math` and `serde`. The
crate never depends on `xrf-game-world`, `xrf-game-loop`, `xrf-game-config`, `xrf-game-hooks` or any system crate. Like
`xrf-game-attributes`, it is a vocabulary crate, and no vocabulary crate depends on another.

## Intent

- `CreatureIntent` holds the continuous input of a creature's controller to its body: a `MoveInput`, the heading to face
  and the aim of the firearm. Player input and AI controllers write it the same way, and the body's systems only read
  it.
- `MoveInput` is either `Keys`, a `MovementInputState` that the body's own rules turn into motion, or the `Velocity`
  that an AI computed.
- `CreatureRequests` holds one-shot requests: use-key presses, firearm commands, an item to take in hand, items to use,
  a launch off the ground, a knockdown and a stagger, each list in the order given. The system that acts on a part
  consumes all of it at its next step. A creature with no requests has no row.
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

- `MovementCapabilities` lists what a creature's body may do in a step: move at all, run, sprint and jump. The game
  state builds it from the body's limits, such as stamina. The default permits all four, so a mover without a stamina
  row never tires.
- `StaminaExertion` passes the exertion of a body over a tick from movement to vitals. It holds the `StaminaActivity`
  over the tick's game seconds (X-Ray `ConditionWalk` and `ConditionStand`) and whether the body jumped
  (`ConditionJump`). `of_creature` returns a tick of standing over no game time, which costs nothing.
- `StaminaActivity` is standing, walking with accelerate held, running or sprinting. Standing also covers being in the
  air and anything else not on foot.

## View

- `PlayerLens` holds the vertical field of view (`FIELD_OF_VIEW`, 67.5 degrees) and the near-plane distance (`NEAR`, 0.2
  m). Presentation draws with it, and movement shortens a lean by it.

## Combat

- `Shot` is a round leaving a barrel, as the X-Ray `CShootingObject::FireBullet` receives it:
  - the weapon, the shooter and the ammo's entity;
  - the aim (`ShotAim`), an origin and direction in engine space taken from the holder's eye;
  - the dispersion its pellets draw from;
  - each pellet's speed, power, impulse, range and piercing, with the round's factors applied;
  - the weapon's chance to hit the player from far away.
- `ProjectileLaunch` is a projectile leaving a launcher: who holds it, the projectile's entity, the aim, the speed, and
  whether it is raised for its drop.
- `Strike` is a strike with a weapon that lands: who strikes, with what, the aim, and the `StrikeReach` and `StrikeHit`
  of its definition, with how many it hits and what share each takes of the last. A monster's strike is defined by the
  same reach and hit.
- `Hit` is damage a creature takes, as the X-Ray `SHit`. It names the target, the object that caused it, the weapon if
  any, the bone hit (none when no bone), the damage type, the power, the armour piercing, and the direction and impulse
  it pushes with.
- `ViewState` is the extra turn that recoil gives a creature's view beyond its controller's heading. It is game state,
  so a kick changes aim without presentation. Presentation only interpolates it between ticks.
- `Hit::damage_type` says what weakens the hit and what it does. What deals the hit names the type in its definition: a
  round, a strike with a weapon or a body, an explosion, a creature's body for its hard landings.
- `DamageTypes` holds the names of the damage types that a tree defines, each at its `DamageTypeId`. The game state
  reads them once. An id holds only within one game, so saves and digests use the name.

## Sound

- `SoundCue` is a sound that an object makes. Creatures nearby hear it in the same tick, and presentation plays it. It
  names its kind, its `SoundReference`, the object making it, its position in engine space and its volume relative to
  the sound's own. Any system can emit cues without depending on the sound system.
- `SoundReference` is the name of a `sound` definition (`SoundDefinitionKind`), as a weapon or an item has it, or the
  path of a recording relative to `sounds\`, as X-Ray's materials and levels do.
- `SoundKind` is the kind of a sound, as the X-Ray `ESoundTypes`: a step, a collision, a firearm draw, holster, shot,
  empty click or reload, a strike with a weapon, an item use or an explosion. The maker sets it, and each reader
  interprets it. Presentation routes and scales the cue by it.

## Checks

Run `cargo test --locked -p xrf-game-contract` from the repository root.
