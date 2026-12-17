# xrf-game-movement

Creatures' moving bodies, modelled on Unreal's `UMoverComponent`. `Movement` keeps no state: it steps one `Mover` row at
a time (the eye, the `MovementMode`, and the walking state with its physics character and strides) using the game's
`MovementConfig`. The player is one mover among others.

Each step's `MovementContext` lends:

- the mover, and what its controller asks: the held `MovementInputState` and the `MovementHeading`, already turned by
  any recoil, both from [xrf-game-contract](../xrf-game-contract/README.md);
- its `MovementCapabilities`, what the body may do, which it obeys and never asks why: the game makes them from the
  creature's stamina ([xrf-game-vitals](../xrf-game-vitals/README.md));
- the physics world, the level's ladders, the object registry and the game's time factor;
- where to send `MoverEvent`s, and the `StaminaExertion` ([xrf-game-contract](../xrf-game-contract/README.md)) it
  writes for vitals to spend.

Each step writes the creature's feet position to the registry: as a move, or as a teleport for its cause when the
mover was posed or recovered from a fall out of the level since the last step. Movement knows nothing about graph levels. On a new game or level entry, the game teleports
the record and `Mover::enter_level` stands the camera at eye height over the arrival point. `Movement::forget` removes
released or offline movers from the physics world.

## Commands and input

- **`MovementCamera`** is in engine space and looks along `+z` when unrotated, as in X-Ray. Its heading has yaw (from
  `+z` towards `+x`) and pitch (down, clamped short of vertical), and no roll. It interpolates between ticks for
  presentation.
- **What the game tells a mover** comes through the game state's commands, not a type of this crate:
  - **`MovementInput`**: the contract's `MovementInputKind` (an action pressed or released, a lean toggled, or all
    actions released, already mapped through bindings) with its time, and a heading, the absolute view heading, both to
    the creature's controller. Movement never integrates the mouse itself;
  - a pose, `Mover::stand`: a walking actor is removed and recreated under the camera, with no stride counted for the
    jump. It refuses with a `MovementError`, changing nothing, a walker's pose whose feet would lie outside the physics
    world's frame, where the walking step could not make it; a flyer is posed anywhere;
  - noclip, `Mover::toggle_mode`: switch between flying and walking. It refuses a walk there likewise.
- The game applies each input to the creature's `MovementInputState`, which holds the held actions, the sprint toggle's
  presses counted and the toggled lean. A step reads it and never writes it (`MovementContext` lends it shared).
- **`MovementSprint`**, the mover's own, is whether sprinting is toggled on: each step turns it over once for each press
  counted since the last, in either mode, and walking ends it unless running forward standing off a ladder, as stopping
  does. A pose, a flight and a level entered keep it.

## Modes

Each step applies the heading first, then moves.

- **`FlyMode`** is a spectator camera that passes through everything: forward and back along the view, sideways, and
  straight up and down, at `speed` m/s times `boost` with the accelerate key held. Diagonals are not faster. Its `step`
  is public, so the game's free camera flies by the same rule.
- **`WalkMode`** moves like X-Ray's actor, with settings from the tree's `[actor]` section (missing or invalid keys keep
  Anomaly's values and are logged). Call of Pripyat's actor runs at 3.8 m/s, Anomaly's at 2.77 m/s.
  - Control acceleration is `walk_accel` times the pace factors (run, back, standing strafe, sprint), and speed is
    capped at a tenth of it. In the air the actor barely steers (`air_control_param`).
  - Sprint applies while running forward, or sideways while standing, as in `Actor_Movement.cpp`; it adds nothing to
    sideways movement alone.
- **`MovementModes`** keeps every mode's settings, so toggling noclip never loses the walking settings. The actor enters
  the physics world on its first walking step and leaves it when it starts flying.

## Stances and capabilities

- **Jump:** Up jumps at `jump_speed`. The eye sits `camera_height_factor` up the collision box.
- **Crouch:** Down crouches to `ph_box1`'s height, or `ph_box2`'s with accelerate held, slowed by `crouch_coef`. It
  works only on the ground and where the shorter capsule fits. Releasing stands up once there is room. A crouching actor
  cannot jump or sprint, and the eye eases to the new height.
- **Capabilities** limit the keys as X-Ray's `CanMove`, `CanJump`, `CanRun` and `CanSprint` do: with no walk, the move
  keys do nothing; with no sprint, no sprinting; with no jump, no jumping; with no run, walking only. A sprint toggle
  refused is kept for when the body may sprint again. Each step reports its activity and any jump as exertion, which
  vitals spends before the tick's hits.
- `WalkState::control` keeps the acceleration the keys pushed with, which the camera effects read.

## Jumping, falling and landing

A jump needs the actor on the ground, the jump key released since the last jump or landing, and `s_fJumpTime` passed.
After `s_fFallTime` off the ground the actor is falling, and touching ground is a landing. A landing latches the jump
key and, above 4 m/s, holds a landing state for `s_fLandingTime1`. Jumps and landings are events, which the game passes
to scripts' `CActor_on_jump` and `CActor_on_land` listeners.

**Fall damage:** the impact speed is the fall speed or the slide speed times `fPHFriction`, whichever is larger (the
whole speed on a passable material), times the material's `fBounceDamageFactor`. Above `[actor]` `ph_crash_speed_min`,
the landing carries a `MovementCrash` with power scaled towards `ph_crash_speed_max`: radiation on an injurious
material, else a strike. Monolith counts every contact, but walking never reaches the minimum, so only landings count.

**Falling out of the level:** a fall accelerates up to 150 m/s, X-Ray's character speed limit. Once the feet are 10 m
below the level's lowest face, a warning names the spot and the actor is placed back where it last stood on solid
ground (`WalkState::ground_feet`), or where it entered the physics world. X-Ray leaves such an actor falling forever.

## Leaning

The lean keys roll the torso up to 45° (`ACTOR_LOOKOUT_ANGLE`), easing in over time. Pressing both, jumping, falling
or landing stands the actor up, and a leaning actor cannot run or sprint. `MovementCamera::leaned` moves the eye as
X-Ray's `CActor::cam_Update` does (on a circle of half the eye height, rolling the view by a quarter of the lean); the
camera the loop keeps stays upright.

A lean never looks through a wall. `WalkLean` follows X-Ray's `cam_Lookout`: the space between the eye and the near
plane, a box turned with the leaned view, must meet no solid level face. The whole lean is tried first, so leaning away
from a wall the actor stands against is whole; where it is blocked, the actor leans as far as stays clear, and not at all
into a wall it touches. The box is `PlayerLens`'s at a fixed 21:9, never the window's, so a lean plays the same on every
screen. Passable faces (bushes, anomaly fields), obstacles and creatures do not shorten it.

## Ladders

`MovementLadder` is a ladder's box from the spawn: its longest axis is the climb direction, its middle axis the width,
and its shortest axis points to the climbing side. Boxes thinner than 0.2 m are thickened backwards.

`WalkLadder` follows X-Ray's `CElevatorState`:

- walking into a ladder while looking along it starts climbing;
- near an end, the keys walk the actor off towards that end;
- climbing moves along the ladder at a tenth of the push times `climb_coef`, without gravity, never running;
- backing off or stepping sideways leaves the ladder.

The level collision has no ladder shape, so the ladder being climbed blocks pushing through its front.

## Footsteps

- `Mover::get_footing` reports the walking actor's feet, ground material, the passable material it stands in (water,
  bushes), its pace and its speed after each step.
- `WalkStrides` measures ground distance each tick and emits a step event per stride, standing in for X-Ray's leg
  animation. Steps, jumps and landings name the material they sound on (a passable one before the ground), and
  [xrf-game-sound](../xrf-game-sound/README.md) chooses their sounds.
- The registry's teleports tell presentation whether to interpolate the camera, snap it, or cut.
- Step faults, such as the physics world refusing the actor, are returned and stop the loop.

The crate depends on the loop, the object registry, the world's stores, the contract and the physics world, never on
another system.

## Checks

Run `cargo test --locked -p xrf-game-movement` from the repository root.
