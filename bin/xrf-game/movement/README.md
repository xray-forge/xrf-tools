# xrf-game-movement

Player movement, a game loop system (`xrf-game-loop`'s `LoopSystem`): the camera, the heading presentation sets, held
input, and the `MovementMode` that turns them into motion each step, either flying or walking in the physics world
(`xrf-physics`). Each step's `MovementContext` provides the physics world, the object registry with the player's id,
and the event destination.

Each step writes the player's position at the feet, keeping the record's graph level and vertices: as a move
(`ObjectRegistry::move_to`), or as a counted teleport (`teleport_to`) when the camera was posed since the last step.
Movement knows no graph levels: the game teleports the player record at new game start and level entry
(`Movement::enter_level` stands the camera at eye height over the arrival's feet with the heading given, leaving any
walking actor of the level left behind), and steps keep it there.

## Commands and input

- `MovementCamera` is in engine space and looks along `+z` unrotated, like X-Ray's. `looking_at` and `facing` set yaw
  and pitch without roll (`MovementHeading`: yaw from `+z` towards `+x`, pitch down, clamped short of vertical). It
  interpolates between ticks for presentation.
- `MovementCommand` is applied between steps:
  - `MovementInput`: an action pressed or released, or every action released, already mapped through bindings and
    stamped with platform time.
  - `Face`: the absolute view heading from presentation; movement never integrates the mouse.
  - `SetCamera`: a pose from the control endpoint. A walking actor is removed and recreated under the camera at its
    standing eye height, with no stride counted across the jump.
  - `ToggleMode`: the noclip toggle between flying and walking.
- `MovementInputState` holds held actions and the sprint toggle (`Sprint` presses toggle it, like Call of Pripyat's
  `g_sprint_toggle on`).

## Modes

Each step first applies the heading, then moves.

- `FlyMode` is a spectator camera through everything: forward and back along the view, sideways along its right, up
  and down vertically, at `speed` m/s times `boost` with accel held; diagonals are not faster. Its `step` and
  `MovementInputState::apply` are public, so presentation's free camera flies by the same rule; one step is exact for a
  straight line.
- `WalkMode` moves like X-Ray's actor, read from the tree's `[actor]` (`WalkMode::read` through `xrf-game-config`;
  missing or invalid keys keep Anomaly's values as issues). Call of Pripyat's actor runs at 3.8 m/s and Anomaly's at
  2.77. Control acceleration is `walk_accel` times the pace factors (run unless accel, back, standing strafe, sprint),
  and speed is capped at a tenth of it (`PHMovementControl.cpp`); in the air it barely steers (`air_control_param`).
  Sprint applies while running forward or sideways standing, as in `Actor_Movement.cpp`, and adds nothing sideways
  alone.
- `MovementModes` keeps every mode's settings, so toggling noclip never loses walking settings. Up jumps at
  `jump_speed`, and the eye sits `camera_height_factor` up the box. The actor enters the physics world on the first
  walking step (`WalkState`) and leaves when flight steps.
- Down crouches (`WalkStance`) to `ph_box1`'s height, or `ph_box2`'s with accel, slowed by `crouch_coef`, only on the
  ground and where the shorter capsule fits. Releasing stands up once the standing capsule fits. Crouched, the actor
  cannot jump or sprint, and the eye eases to the new height.

## Footsteps and faults

- `Movement::get_footing` reports the walking actor's `MovementFooting` after each step: feet, ground material,
  `WalkPace` and speed.
- `WalkStrides` measures ground distance every tick and emits a `MovementEvent::Step` per pace stride, standing in for
  X-Ray's leg animation cycle. The game plays footsteps from these.
- The registry's teleport count (poses counted by steps, new game starts and level entries by the game) tells
  presentation whether to snap or interpolate the camera.
- Step faults, such as the physics world refusing the actor, are returned and stop the loop.

The crate depends on the loop, the object registry and the physics world, never on another system.

## Checks

Run `cargo test --locked -p xrf-game-movement` from the repository root.
