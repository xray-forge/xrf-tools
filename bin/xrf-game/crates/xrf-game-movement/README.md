# xrf-game-movement

Moves the bodies of creatures: by keys, over the navigation mesh, in flight and in falls. `Movement` keeps no state. It
steps one creature at a time over two rows of the world, using the game's `MovementConfig`:

- `Mover`, which every online creature has: its `MovementMode`, its velocity and any pending launch.
- `CharacterBody`, only for a creature moved by keys, which is the player: its eye, walking state, strides, sprint
  toggle and pending teleport.

## Stepping a creature

A `MovementContext` holds the inputs of a step. Three of them come from other parts of the game:

- The controller's `MoveInput` (keys held, or a velocity) and `MovementHeading`, already turned by any recoil, from
  [xrf-game-contract](../xrf-game-contract/README.md).
- `MovementCapabilities`, the moves the body may make, built from stamina
  ([xrf-game-vitals](../xrf-game-vitals/README.md)). The step writes back a `StaminaExertion` for vitals to spend.
- A physics character for a creature that is launched or falling, when `Mover::needs_character` holds.

Each step writes the creature's feet to the registry: as a teleport after a pose or a recovery, else as a move.

A step fails when the physics world refuses the actor or its move, which stops the loop. `Movement::forget` removes
released or offline bodies from the physics world. On a level entry, the game teleports the record and calls
`CharacterBody::enter_level`.

## Commands

- **A pose** goes through `CharacterBody::stand`, and **noclip** through `Mover::toggle_mode`. A flyer can be placed
  anywhere. Both fail with a `MovementError` and change nothing when a walker's feet would lie outside the physics
  world's frame.
- **`MovementCamera`** looks along `+z` when unrotated, as in X-Ray. Yaw turns from `+z` towards `+x`, pitch is down and
  clamped short of vertical, and there is no roll. The camera interpolates between ticks.
- **`MovementSprint`** is turned over by each press of the sprint key. While walking it turns off unless the actor runs
  forward, standing and off a ladder. A pose, a flight or a level entry keeps it.

## Modes

- **`NavWalkMode`** walks every creature but the player on the level's navigation mesh
  ([xrf-navigation-mesh](../../../../crates/xrf-navigation-mesh/README.md)), outside the physics world. It follows the
  requested velocity and slides along the walls in its way. At a ledge its way leads down, it is put on the ground
  below. Speed, turning rate and arrival are the controller's.
- **`FallMode`** carries a launched creature through the physics world until ground holds it.
- **`FlyMode`** is a spectator camera that passes through everything, at `speed` m/s times `boost` with accelerate held.
- **`WalkMode`** moves like X-Ray's actor, with settings from the tree's `[actor]`. Control acceleration is `walk_accel`
  times the pace factors, and speed is capped at a tenth of it. Call of Pripyat's actor runs at 3.8 m/s, and the
  defaults give 2.77 m/s.

`MovementModes` keeps the settings of flying and walking, so toggling noclip never loses them.

## Walking

- **Sprint** needs the forward key, alone or with a sideways one, without accelerate, crouch or a ladder.
- **Crouch** lowers the actor to `ph_box1`'s height, or `ph_box2`'s with accelerate held. It starts only on the ground,
  and ends once there is room to stand.
- **Capabilities** limit the keys as X-Ray's `CanMove`, `CanJump`, `CanRun` and `CanSprint` do. A refused sprint keeps
  its toggle until the body may sprint again.
- **Jumping** needs the actor upright on the ground, the jump key released since the last jump or landing, and
  `s_fJumpTime` passed. In the air the keys barely steer (`air_control_param`).
- **Landing** follows `s_fFallTime` off the ground. Above 4 m/s it also holds a landing state for `s_fLandingTime1`.
- **Fall damage** starts above `ph_crash_speed_min` and takes all health at `ph_crash_speed_max`. The contact speed
  depends on the ground's material (`CollisionMaterial`), and the damage type is the body's: one for burning materials,
  one for any other.
- **Falling out of the level:** 10 m below the lowest face, the actor is placed back where it last stood on ground, or
  held where it is when it never did. A warning names the spot. X-Ray leaves such an actor falling forever.

### Leaning

The lean keys roll the torso up to 45° (`ACTOR_LLOOKOUT_ANGLE`, `ACTOR_RLOOKOUT_ANGLE`), easing in over time. Pressing
both, jumping, falling or landing stands the actor up, and a leaning actor cannot run or sprint. The lean bends only the
drawn view (`MovementCamera::leaned`).

A lean never looks through a wall. `WalkLean` shortens it as far as a box in front of the leaned eye stays clear of
solid level faces, and never when leaning away from a wall. The box has a fixed 21:9 aspect, so a lean is the same on
every screen. Passable faces, obstacles and creatures do not shorten a lean.

### Ladders

`WalkLadder` follows X-Ray's `CElevatorState`. Walking into a ladder while looking at it starts climbing, at a tenth of
the push times `climb_coef` and without gravity. Looking more than 20° below level turns a forward push into a descent.
Stepping sideways leaves the ladder. A hold names its ladder by the placement of its object, so a save finds it among
others, and one the level no longer has is let go. A ladder whose object the game lacks, as in a save older than its
definition, cannot be climbed. The level collision has no ladder shape, so the ladder held blocks pushing through its
front.

## Launches

`Mover::launch` queues a change of velocity for the next step, and launches of one tick add up. The player is thrown as
by its own jump, and a flyer ignores a launch. A creature on the mesh leaves it:

- It falls by the walking actor's rules without steering, passing through its own obstacle and meeting every other.
- Landed within 0.3 m of the mesh's floor, it walks on at its landing speed.
- On anything else, such as a crate or another creature, it stands for 0.3 s and then hops (`Hop`) to the nearest floor
  within 2.5 m that it reaches freely. After three hops, or with nowhere to hop, it is put on the nearest floor.
- One that falls out of the level or goes offline in the air returns to where it left the mesh.
- It takes no fall damage.

`Leap` is the jump a monster attacks by (`CControlJump`), flat and fast at its goal. It shares its arc, `JumpArc`, with
the hop.

## Knockback

`Knockback::step` turns the tick's hits into launches and falls, after health took them. A hit adds its impulse over the
body's mass, at most 10 m/s, to the velocity. Of the hits of one tick that push a body, only the hardest throws it.

Whom a hit moves, and from which speed, is in the definition of its damage type. The caller hands it over as a
`KnockbackRule`: whether the hit stops the player on the ground, and its push (`HitPush`), one of four rules:

| Rule    | Shoves                                                       | Knocks down                                         |
| ------- | ------------------------------------------------------------ | --------------------------------------------------- |
| `blast` | anyone, from `shove`                                         | anyone, from the blast speed of its own `BodyBuild` |
| `blow`  | the player from `player_shove`, others from `creature_shove` | anyone, from `knockdown`                            |
| `shot`  | creatures from `creature_shove`, never the player            | creatures from `knockdown`, never the player        |
| `none`  | nobody                                                       | nobody                                              |

- **A shoved player** gets enough lift for the 0.3 s that X-Ray pushes its actor (`CPHMovementControl::ApplyHit`). The
  limit of 10 m/s holds a boar's charge, 22 m/s by its config, to a throw of 5 m instead of 6 m.
- **Other creatures**, which X-Ray never throws, are thrown up off the ground.
- **One that got up lately** is only shoved, at most at 3 m/s: for 3 s the player, 1 s the rest.
- **The dead** fall as the killing hit struck, times `ph_skel_fatal_impulse_factor` unless it was a blast.

## Knockdown

`Knockdowns` drops bodies as ragdolls ([xrf-physics](../../../../crates/xrf-physics/README.md)) and gets the living up
again, in `MovementMode::Down`. The `Knockdown` row alone holds the fall, so it continues from a save bit for bit.

- **Falling:** bodies meet the level, props and other bodies. Groups apart from one another fall in parallel, with the
  same result on any number of threads. A body lies once its parts hardly move for 0.3 s, or after 5 s on the ground,
  2.5 s for the player.
- **Lying** costs nothing and blocks nobody. The dead lie for good, offline too.
- **Rising:** the living get up after 0.5 s where there is room (`StandSearch`): where they lie, or up to a metre aside.
  The player may also get up crouched. After 2 s without room a creature gets up on the nearest floor with some, and the
  player where it was knocked down. Bodies lying on one that gets up fall again.
- **Thrown again:** a blast throws the living that are down once more, and the dead each time. Other pushes only move a
  body that still falls.
- **Budget:** at most `PART_BUDGET` parts fall at once, about 23 people. Past it the living are thrown on their feet,
  and the dead play their death motion and fall once there is room.
- **The player's eye** follows the body down and eases back over its feet as it gets up.

`Knockdowns::end` ends a knockdown at once, for a pose, a flight or another level. The caller provides ragdolls and
get-up motions through the `KnockdownBodies` trait.

## Events

Steps, jumps and landings go out as `MoverEvent`s and name the material they sound on, a passable one before the ground.
[xrf-game-sound](../xrf-game-sound/README.md) chooses their sounds. `WalkStrides` emits a step per stride of ground
covered, where X-Ray uses the leg animation.

The crate depends on the loop, the object registry, the world's stores, the contract and the physics world, never on
another system.

## Checks

Run `cargo test --locked -p xrf-game-movement` from the repository root.
