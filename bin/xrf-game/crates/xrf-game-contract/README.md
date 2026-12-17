# xrf-game-contract

What the game's systems tell each other and what controllers ask of bodies: the rows, messages and commands one crate
writes and another reads, so systems depend on these types instead of on each other. The crate holds data only, with
no system.

## What belongs here

A type belongs here when two or more crates outside it name it and it is a row, message or command one crate writes and
another reads. It carries its fields, constructors, reads of its own fields and invariants of its own state, and
nothing else.

Never here: a config or its read, a store or a group of stores, a system or its context, a hook, a call trait (which
belongs to the crate calling it), presentation text, or a type only one crate names.

Its normal dependencies come only from `xrf-game-objects` (ids), `xrf-game-archive` (the paths the `Archived` derive
writes), `xrf-math` and `serde`. It never depends on `xrf-game-world`, `xrf-game-loop`, `xrf-game-config`,
`xrf-game-hooks` or any system crate. It is a vocabulary crate, as `xrf-game-attributes` is, and no vocabulary crate
depends on another.

## Intent

- **`CreatureIntent`**: what a creature's controller asks its body each tick, as Unreal's `AController` drives an
  `APawn`: the movement keys held, the heading to face and where to aim its firearm. The player's input and AI
  controllers write it alike, and the body's systems read it and never write it.
- **`CreatureRequests`**: what a creature is asked to do once: the use key's presses, the firearm commands and the items
  to use, each list in the order given. The system that makes a part takes it whole.
- **`MovementInputState`**: the held `MovementAction`s, the sprint toggle's presses counted (whether sprinting is on is
  the body's, as Call of Pripyat's `g_sprint_toggle on` turns it) and the toggled lean (as `g_lookout_toggle`: a press
  leans that way or stands up, and releasing every key keeps it).
  `apply` takes a `MovementInputKind` (a press or release, a lean toggle, or every key released), and `get_lean` gives
  the `MovementLean` asked for, none for both sides at once.
- **`MovementHeading`**: a yaw and a pitch in engine space, with no roll. `of` gives a direction's heading, `turned`
  turns it with pitch clamped short of vertical, and `get_rotation` gives its rotation.
- **`WeaponCommand`**: what a controller asks of the firearm in hand: the trigger or sights pressed or released, a
  reload, the next ammo type, or the next or previous fire mode.

## Movement

- **`MovementCapabilities`**: what a creature's body may do in a step, as Unreal's `FMovementProperties` says what a
  pawn can do: move at all, run, sprint and jump. Movement obeys it; the composition makes it from what limits the
  body, such as the creature's stamina. The default permits all four, as a mover with no stamina row is never tired.
- **`StaminaExertion`**: what a creature's body did over a tick that costs stamina, as movement tells vitals: its
  `StaminaActivity` over the tick's game seconds (X-Ray's `ConditionWalk` and `ConditionStand`) and whether it jumped
  (`ConditionJump`). `of_creature` gives a tick of standing for no game time, which costs nothing.
- **`StaminaActivity`**: what the body did over the step: standing (also in the air or anything not on foot), walking
  with accelerate held, running or sprinting.

## View

- **`PlayerLens`**: the world lens's vertical field of view and near distance. Presentation draws through it and
  movement shortens a lean by it, so the two never differ.

## Combat

- **`Shot`**: a round leaving a barrel, as X-Ray's `CShootingObject::FireBullet` receives it. It names the weapon,
  shooter and ammo section, the aim (`ShotAim`: origin and direction in engine space, filled from the holder's eye),
  the dispersion its pellets draw from, and each pellet's speed, power, impulse, range and piercing with the round's
  factors applied, and the weapon's chance to hit the player from afar. A shot needs nothing else to fly.
- **`Hit`**: what a creature takes, as X-Ray's `SHit`. It names the target, the object that caused it, the weapon if
  any, the bone hit (none when no bone), the hit kind, the power and the armour piercing.
- **`ViewState`**: the extra turn recoil gives a creature's view, beyond where its controller faces it. It is game
  state, so a kick changes aim without presentation; presentation only interpolates it between ticks.
- **`HitKind`**: X-Ray's hit types in their order. Each names the immunity that weakens it and the outfit protection
  against it, and says whether it scales by bone, opens wounds and does harm at all.

## Rules

- **`Difficulty`**: the game's difficulty, novice to master (`ESingleGameDifficulty`), which the state saves among its
  game-wide rules. Weapons read it for the hit power of the player's shots, everyone else's carrying the master's, and
  death for the counts of a stalker's drops; `get_index` numbers it as the engine and `drop_manager.ltx` do.

## Sound

- **`SoundCue`**: a sound the game decided an object makes, which presentation plays and the loop never reads back. It
  names its kind, the sound relative to `sounds\`, the object making it, where it sounds in engine space and its volume
  against the sound's own. Any system may emit cues without depending on the sound system.
- **`SoundKind`**: what a sound is, as X-Ray's `ESoundTypes`: a step, a collision, a firearm's draw, holster, shot,
  empty click or reload, or an item's use. The cue's maker says it, and a reader decides what it means to it:
  presentation routes and scales the cue by it.

## Checks

Run `cargo test --locked -p xrf-game-contract` from the repository root.
