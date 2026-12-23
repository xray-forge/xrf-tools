# xrf-game-movement

Creatures' moving bodies. `Movement` keeps no state: it steps one creature at a time over two rows of the world, using
the game's `MovementConfig`. The player is one mover among others.

- `Mover`, which every online creature has: its `MovementMode`, its velocity and a launch it has yet to take.
- `CharacterBody`, only for a creature moved by keys, today the player: the eye, the walking state with its physics
  character, the strides, the sprint toggle and a pending teleport.

Each step's `MovementContext` lends:

- the mover with its body, and what its controller asks: a `MoveInput` (keys held, or a velocity) and the
  `MovementHeading`, already turned by any recoil, both from [xrf-game-contract](../xrf-game-contract/README.md);
- its `MovementCapabilities`, which say what the body may do. Movement obeys them without asking why. The game builds
  them from the creature's stamina ([xrf-game-vitals](../xrf-game-vitals/README.md));
- the physics world, the level's ladders, its AI map as a `NavFloor`, the object registry and the game's time factor;
- the physics character of a creature that is launched or falling (`Mover::needs_character`);
- where to send `MoverEvent`s, and the `StaminaExertion` ([xrf-game-contract](../xrf-game-contract/README.md)) it
  writes for vitals to spend.

Each step writes the creature's feet position to the registry: as a move, or as a teleport for its cause when the body
was posed or recovered from a fall out of the level since the last step. With the position goes the AI-map node under it
(`NavFloor::find_standing`), the player's too; off the map and in the air the record keeps the node it left. Movement
knows nothing about graph levels. On a new game or level entry, the game teleports the record and
`CharacterBody::enter_level` stands the camera at eye height over the arrival point. `Movement::forget` removes
released or offline bodies from the physics world.

## Commands and input

- **`MovementCamera`** is in engine space and looks along `+z` when unrotated, as in X-Ray. Its heading has yaw (from
  `+z` towards `+x`) and pitch (down, clamped short of vertical), and no roll. It interpolates between ticks for
  presentation.
- **Game commands** reach a body through the game state, not through a type of this crate:
  - `MovementInput` carries the contract's `MovementInputKind` with its time and the absolute view heading, both for the
    creature's controller. The kind is an action pressed or released, a lean toggled, or all actions released, already
    mapped through bindings. Movement never integrates the mouse itself.
  - A pose goes through `CharacterBody::stand`. A walking actor is removed and recreated under the camera, with no
    stride counted for the jump. A flyer can be posed anywhere. A walker's pose fails with a `MovementError` and changes
    nothing when its feet would lie outside the physics world's frame, which the walking step cannot reach.
  - Noclip goes through `Mover::toggle_mode`, which switches between flying and walking. It refuses to walk outside the
    frame in the same way.
- The game applies each input to the creature's `MovementInputState`: the held actions, the count of sprint toggle
  presses and the toggled lean. `MovementContext` lends it shared, so a step reads it and never writes it.
- **`MovementSprint`** belongs to the body and says whether sprinting is toggled on. Each step flips it once for each
  press counted since the last step, in either mode. While walking, it turns off unless the mover is running forward,
  standing and off a ladder. Stopping also turns it off. A pose, flying and entering a level keep it.

## Modes

Flying and walking apply the heading first, then move.

- **`NavWalkMode`** walks every creature but the player on the level's AI map, never in the physics world. It follows
  the velocity asked as far as the `NavFloor` leads, stands the creature on the floor there with the node under it, and
  turns its record to the heading. It decides nothing: speed, turning rate and arrival are the controller's. Off the
  map, on a level without one, or asked nothing, the creature stands. `Mover::get_velocity` is what it really moved at.
- **`FallMode`** carries a launched creature through the physics world, under gravity, until ground holds it (Launches).
- **`FlyMode`** is a spectator camera that passes through everything: forward and back along the view, sideways, and
  straight up and down, at `speed` m/s times `boost` with the accelerate key held. Diagonals are not faster. Its `step`
  is public, so the game's free camera flies by the same rule.
- **`WalkMode`** moves like X-Ray's actor, with settings from the tree's `[actor]` section (missing or invalid keys keep
  the defaults and are logged). Call of Pripyat's actor runs at 3.8 m/s, the defaults' at 2.77 m/s.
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
- **Capabilities** limit the keys as the X-Ray `CanMove`, `CanJump`, `CanRun` and `CanSprint` do. Without move, the
  move keys do nothing. Without run, the mover only walks. Without sprint or jump, it cannot sprint or jump. A refused
  sprint toggle is kept until the body may sprint again. Each step reports its activity and any jump as exertion, which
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
material, else a strike. The engine counts every contact, but walking never reaches the minimum, so only landings count.

## Launches

`Mover::launch` queues a change of velocity, which the mover takes at its next step, like Unreal's `LaunchCharacter`.
Launches queued in one tick add up. The player is thrown as by a jump of its own, a flyer ignores a launch, and a
creature on the AI map leaves it:

- It enters `MovementMode::Falling` and falls by the walking actor's rules, with nothing steering it. It passes through
  its own obstacle and meets every other.
- Its physics character is made on its feet for each step and removed after it. A character made anew moves on bit for
  bit, so a save, a level change or going offline has nothing of a fall to carry over.
- Where ground holds it within 0.3 m of the map's floor (`NavFloor::find_landing`), it walks on at the speed it landed
  with.
- On anything else, such as a crate, a railing, another creature or a body lying there, it stands for 0.3 s and then
  hops (`Hop`) to the nearest floor within 2.5 m that its body gets to freely. A hop that fails goes for the next floor.
  After three, or with nowhere to hop, it is put on the floor nearest it. Off the map it stands where it landed, and its
  path fails.
- `FallState` keeps where it left the map. One that falls out of the level or goes offline in the air is stood back
  there. Creatures take no fall damage yet.
- In the air and before a hop its mind goes on: it turns and aims, keeps its path, and asks for no move.
- A launch with no lift lands at the next tick.

In the air a player holding no key keeps its speed, as in X-Ray; the keys steer it by `air_control_param`.

`Leap` is the jump a monster attacks by (`CControlJump`): flat and fast at its goal, found only where the body gets
there freely. It shares its arc, `JumpArc`, with the hop.

**Falling out of the level:** a fall accelerates up to 150 m/s, X-Ray's character speed limit. Once the feet are 10 m
below the level's lowest face, a warning names the spot and the actor is placed back where it last stood on solid
ground (`WalkState::ground_feet`), or where it entered the physics world. X-Ray leaves such an actor falling forever.

## Knockback

`Knockback::step` turns the tick's hits into launches and falls, after health took them. A hit adds its impulse over the
body's mass, at most 10 m/s (`MOST_SPEED`), to how the body goes. Of several hits in one tick only the hardest throws.

- **The player** follows X-Ray's `CPHMovementControl::ApplyHit`. On the ground a burn, shock, strike or wound stops it.
  A wound or explosion throws it, from 0.5 m/s. X-Ray pushes for 0.3 s and then stops the actor. Here one on the ground
  is thrown up enough to be in the air that long, so a bite moves it as far. A boar's charge, 22 m/s by its config, is
  held to the most speed and throws 5 m instead of 6 m.
- **Other creatures**, which X-Ray never throws, are thrown by an explosion from 0.5 m/s and by any other hit from
  3 m/s, always at least a little up. A rifle's bullet gives a man about 2 m/s and throws no one.
- **Knocked down** is anyone a blast gives the speed its section's `BodyBuild` names, or any other hit 3 m/s; the player
  only by a wound, a boar's charge among them. One that got up lately is steady and only shoved: for 3 s the player,
  1 s the rest.
- **The dead** fall as what killed them struck, times their section's `ph_skel_fatal_impulse_factor`.

## Knockdown

`Knockdowns` has bodies fall limp as ragdolls ([xrf-physics](../../../../crates/xrf-physics/README.md)) and the living
get up again. A `Knockdown` row holds where each part of the body is, how it moves and the stage it is in. It is all
there is of a fall: the ragdoll itself is made anew each tick, so a fall goes on from a save bit for bit. The mover is
in `MovementMode::Down` meanwhile.

- **Falling.** Bodies near one another fall together, and groups apart fall side by side on the caller's pool with the
  same result on any number of threads. A body lies once its parts hardly move for 0.3 s, or after 5 s on the ground
  (2.5 s for the player). Bodies meet the level, props, whoever stands and whoever lies.
- **Lying.** One that lies costs nothing, dead or alive, and stands in nobody's way. The dead lie for good, offline too.
- **Rising.** The living get up after 0.5 s, by the motion nearest to how they lie, where there is room to stand
  (`StandSearch`): where they lie, else up to a metre aside, as from a wall leaned on. The player also gets up crouched
  under a low ceiling. After 2 s without room a creature gets up on the nearest floor with some, and the player where it
  was knocked down. What lies on one getting up falls again.
- **Thrown again.** A blast throws the living that are down once more, and the dead each time. Other hits only push a
  body that still falls.
- **Budget.** At most `PART_BUDGET` parts fall at once, about 23 people. No fall is ever cut short for another. Past the
  budget the living are thrown on their feet instead, and the dead play their death motion and fall once there is room.
- **The player's eye** follows its head as it falls and eases back over its feet as it gets up.

A row saved with the parts of another ragdoll than the creature has now, as after its visual changed, is let go: the
living stand where they lay and the dead fall anew.

`Knockdowns::end` stands a creature at once, for a pose, flight or another level. What a ragdoll is made of and how a
creature gets up are the caller's, asked through the `KnockdownBodies` trait, so this crate never names a skeleton.

## Leaning

The lean keys roll the torso up to 45° (`ACTOR_LOOKOUT_ANGLE`), easing in over time. Pressing both, jumping, falling
or landing stands the actor up, and a leaning actor cannot run or sprint. `MovementCamera::leaned` moves the eye as
X-Ray's `CActor::cam_Update` does (on a circle of half the eye height, rolling the view by a quarter of the lean); the
camera the loop keeps stays upright.

A lean never looks through a wall. `WalkLean` follows the X-Ray `cam_Lookout`. The space between the eye and the near
plane is a box turned with the leaned view, and it must not meet a solid level face.

- The full lean is tried first, so leaning away from a wall the actor stands against is never shortened.
- When the full lean is blocked, the actor leans as far as stays clear, and not at all into a wall it touches.
- The box uses the `PlayerLens` field of view at a fixed 21:9 aspect, never the window's, so a lean is the same on
  every screen.
- Passable faces (bushes, anomaly fields), obstacles and creatures do not shorten a lean.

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

- `CharacterBody::get_footing` reports the walking actor's feet, ground material, the passable material it stands in
  (water, bushes), its pace and its speed after each step.
- `WalkStrides` measures ground distance each tick and emits a step event per stride, standing in for X-Ray's leg
  animation. Steps, jumps and landings name the material they sound on (a passable one before the ground), and
  [xrf-game-sound](../xrf-game-sound/README.md) chooses their sounds.
- The registry's teleports tell presentation whether to interpolate the camera, snap it, or cut.
- Step faults, such as the physics world refusing the actor, are returned and stop the loop.

The crate depends on the loop, the object registry, the world's stores, the contract and the physics world, never on
another system.

## Checks

Run `cargo test --locked -p xrf-game-movement` from the repository root.
