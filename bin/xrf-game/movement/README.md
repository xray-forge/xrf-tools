# xrf-game-movement

The player's movement, a system of the game loop (`xrf-game-loop`'s `LoopSystem`): the camera, which way presentation
faces it, what the player holds, and the `MovementMode` that turns that into motion each step: flying, or walking on the
physics world (`xrf-physics`), which its context (`MovementContext`) hands it each step with the object registry, the
player's id in it and where it tells its events. Each step writes the player's place where its feet stand, keeping
the graph level and vertices its record holds: a move (`ObjectRegistry::move_to`), or a teleport (`teleport_to`,
counted by the registry) where the camera was posed somewhere since the last step, however many times. Movement knows
no graph level: the game teleports the player's record to the level it plays at a new game's start and as a level is
entered (`Movement::enter_level` stands the camera at the level's start and leaves that teleport to the game), and
the steps keep it there.

- `MovementCamera` stands in the engine's space, looking along `+z` unturned as X-Ray's camera does; `looking_at` and
  `facing` turn and pitch it without roll (`MovementHeading`: yaw from `+z` towards `+x`, pitch down, held short of
  straight up or down), and it blends between ticks for presentation.
- `MovementCommand` is what the system takes between steps: the player's input, already read through their bindings
  (`MovementInput`: an action down or up, or every action let go, stamped with the platform's time); `Face`, the view's
  heading as presentation turned it, absolute (plan decision 26: movement never integrates the mouse); the camera's
  pose as the control endpoint sets it (`SetCamera`: a walking actor is taken out of the physics world and put back
  under the posed camera at its standing eye height, with no stride counted across the gap); and the noclip toggle
  between flying and walking.
- `MovementInputState` holds the actions held and whether sprinting is toggled on (`Sprint` presses toggle it, as Call
  of Pripyat's `g_sprint_toggle on` plays it).
- Each step first faces the camera by the heading given, then moves it. `FlyMode` is a spectator's free camera through
  everything: forward and back fly where it looks, sideways along its right, up and down straight up and down; `speed`
  metres a second, times `boost` while accel is held, diagonals no faster. Its `step` and
  `MovementInputState::apply` are public: the game's free camera, presentation's and never the loop's, flies by the
  same rule from its last change, one step being exact for a straight line.
- `WalkMode` moves the actor as X-Ray's does, read from the tree's own `[actor]` (`WalkMode::read`, through
  `xrf-game-config`; a key it lacks or cannot read keeps Anomaly's and is an issue), so Call of Pripyat's actor runs
  at 3.8 m/s and Anomaly's at 2.77: the control acceleration is `walk_accel` times the pace's factors (running unless
  accel is held, the back factors going backwards, the strafe factors sideways standing, the sprint factor), and the
  speed is held to a tenth of it (`PHMovementControl.cpp`), reached at that acceleration on the ground and barely
  steered in the air (`air_control_param`). Sprint holds while forward or a side is held and the actor runs standing,
  as X-Ray's (`Actor_Movement.cpp`), adding nothing sideways alone.
- `MovementMode` is which mode the player moves in and `MovementModes` how each moves, kept whichever is in use, so
  the noclip toggle never loses what was read for walking. Up jumps at `jump_speed`; the eye stands
  `camera_height_factor` up the box. The actor is put in the physics world the first time walking steps (`WalkState`)
  and taken out when flight steps.
- Down crouches (`WalkStance`): to `ph_box1`'s height, or `ph_box2`'s with accel held, slowed by `crouch_coef`, on the
  ground only and only where the shorter capsule fits; letting go stands up once the standing one fits. Crouched, the
  actor neither jumps nor sprints, and the eye eases to the box's height.
- `Movement::get_footing` reports what the walking actor stands on after each step (`MovementFooting`: its feet, the
  ground's game material, its `WalkPace` and speed). `WalkStrides` counts the feet along the ground every tick and tells
  a `MovementEvent::Step` each stride of the pace (a stand-in for X-Ray's leg animation cycle), which the game plays its
  footsteps by. The registry's count of the player's teleports (a pose, counted by a step; a new game's start and a
  level entered, counted by the game) is what presentation tells a camera stood at its place from one moved there by.
- A step's fault (the physics world refusing the actor) is answered, not logged and stepped through: the loop stops on
  it.

It depends on the loop, the object registry and the physics world, never on another system.

## Checks

Run `cargo test --locked -p xrf-game-movement` from the repository root.
