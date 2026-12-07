# xrf-game-movement

Creatures' moving bodies, as Unreal's `UMoverComponent` moves a pawn: `Movement` is a stateless rule stepped over one
`Mover` row at a time (the eye, the `MovementMode`, the walking state with its physics character and strides) with the
game's `MovementConfig` (every mode's settings and the collision materials). Each step's `MovementContext` lends the
mover, what its controller asks (the held `MovementInputState` and the heading, already turned by any kick its view
took), its stamina (`xrf-game-vitals`), whose latches it obeys, the physics world (`xrf-physics`), the level's ladders,
the object registry, the game's time factor, the `MoverEvent` destination and the `StaminaExertion` it writes for
vitals to spend. The game keeps the rows, the controller's intent and the config; the player is one mover among
others.

Each step writes the creature's position at the feet, keeping the record's graph level and vertices: as a move
(`ObjectRegistry::move_to`), or as a counted teleport (`teleport_to`) when the mover was posed since the last step.
Movement knows no graph levels: the game teleports the record at new game start and level entry (`Mover::enter_level`
stands the camera at eye height over the arrival's feet facing the heading given, leaving any walking actor of the
level left behind), and steps keep it there. `Movement::forget` takes the actors of released or offline movers out of
the physics world.

## Commands and input

- `MovementCamera` is in engine space and looks along `+z` unrotated, like X-Ray's. `looking_at` and `facing` set yaw
  and pitch without roll (`MovementHeading`: yaw from `+z` towards `+x`, pitch down, clamped short of vertical). It
  interpolates between ticks for presentation.
- `MovementCommand` is what presentation and the control endpoint tell the player, which the game routes between
  steps: input and heading to the player's intent, a pose and the noclip toggle to its mover.
  - `MovementInput`: an action pressed or released, or every action released, already mapped through bindings and
    stamped with platform time.
  - `Face`: the absolute view heading from presentation; movement never integrates the mouse.
  - `SetCamera`: a pose (`Mover::stand`). A walking actor is removed and recreated under the camera at its standing
    eye height, with no stride counted across the jump.
  - `ToggleMode`: the noclip toggle between flying and walking (`Mover::toggle_mode`).
- `MovementInputState` holds held actions, the sprint toggle (`Sprint` presses toggle it, like Call of Pripyat's
  `g_sprint_toggle on`) and the toggled lean (`ToggleLean`, as `g_lookout_toggle` plays it: a press leans that side or
  stands up, clearing the other, and a release of every key keeps it).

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
- Stamina gates the keys as `CanMove`, `CanJump`, `CanRun` and `CanSprint` do: exhausted, the move keys do nothing;
  below the sprint threshold the actor neither sprints nor jumps; limping, it walks. Each step writes its activity
  over game time and any jump into its exertion, which vitals spends after the tick's hits.
- `WalkState::control` keeps the control acceleration the keys pushed with, which presentation's camera effects read.

## Jumping, falling and landing

Up jumps from the ground once the jump key was released since the last jump or landing and `s_fJumpTime` has passed
(`CanJump`). Off the ground for `s_fFallTime` the actor counts as falling; touching ground then is a landing, which
latches the jump key and, faster than 4 m/s, holds a landing for `s_fLandingTime1`. Each jump and landing is a
`MovementEvent` (`MovementJump`, `MovementLanding` with the impact speed), told as a `MoverEvent` naming its mover;
the game tells scripts' `CActor_on_jump` and `CActor_on_land` listeners from them.

A landing hurts as `CPHMovementControl::UpdateCollisionDamage` measures it: the ground counts its contact at the fall's
speed or the slide's times `fPHFriction`, whichever is more, a passable material the whole speed, each times its
`fBounceDamageFactor` (`CollisionMaterials` in `MovementConfig`). Past `[actor]`'s
`ph_crash_speed_min` the landing carries a `MovementCrash` whose power is the share of the way to `ph_crash_speed_max`,
radiation on an injurious material, else a strike, for the game to hit the actor with. Monolith counts every contact;
walking never nears the least speed, so only landings are counted.

A fall gains speed up to 150 m/s, X-Ray's character velocity limit (`default_l_limit`), which also keeps it within the
physics engine's. X-Ray leaves an actor fallen below the level falling; here, once its feet are 10 m below the level's
lowest face, a warning names where it fell and the step poses it standing at `WalkState::ground_feet`: the feet where it
last stood with ground straight under them, or where it entered the physics world.

## Leaning

The lean keys roll the torso to `±π/4` (`ACTOR_LOOKOUT_ANGLE`), easing at four times the eye height's share a second
(`angle_inertion_var`); both sides at once, a jump, a fall or a landing stand it up, and a leaning actor cannot run or
sprint. `WalkState::lean_roll` is the roll; `MovementCamera::leaned` bends an upright eye by it as `CActor::cam_Update`
does (the eye on a circle of half the eye height, the view rolled by a quarter), which presentation draws. The camera
the loop keeps stays upright.

## Ladders

`MovementLadder` is a spawn climbable's box (`CClimableObject::net_Spawn`): its longest half-axis the run, pointing up,
its middle one the width, its shortest the normal towards the climbing side, a box thinner than 0.2 m grown backwards.
`WalkLadder` holds the ladder the actor touches and its `LadderClimb` state as `CElevatorState` steps it: walking into
a ladder looking along it climbs it; near an end the keys walk the actor towards that end; climbing goes along the run
at a tenth of the push times `climb_coef`, without gravity, standing and never running; backing off or stepping
sideways departs. The level collision has no ladder shell, so the held ladder blocks the push through its front
(`MovementLadder::block`).

## Footsteps and faults

- `Mover::get_footing` reports the walking actor's `MovementFooting` after each step: feet, ground material, the
  passable material the body stands in (water, bushes), `WalkPace` and speed.
- `WalkStrides` measures ground distance every tick and emits a `MovementEvent::Step` per pace stride, standing in for
  X-Ray's leg animation cycle. Steps, jumps and landings name the material they sound on, the passable one before
  the ground, and `WalkPace::get_step_power` gives a step's power; `xrf-game-sound` chooses their sounds.
- The registry's teleport count (poses counted by steps, new game starts and level entries by the game) tells
  presentation whether to snap or interpolate the camera.
- Step faults, such as the physics world refusing the actor, are returned and stop the loop.

The crate depends on the loop, the object registry, the world's stores, stamina's rows and the physics world, never on
another system.

## Checks

Run `cargo test --locked -p xrf-game-movement` from the repository root.
