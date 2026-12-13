# xrf-game

The native game binary, an early prototype. It starts a new game from a spawn of an X-Ray game tree, as X-Ray's
`start` does, shows the level the spawn's actor stands on in a window, and walks the actor over it, or flies the
camera. The library holds everything but `main`, so it is tested: arguments, directories, logging, key
bindings, the tree and level, the view, the game systems composed into the loop state, and the run that ties them.
Settings come from [xrf-game-settings](crates/xrf-game-settings/README.md).

## Running

```powershell
cargo make build-game
cargo make run-game --root C:\Games\anomaly --start all
```

`build-game` builds the game and its MCP bridge with the `dev-optimized` profile into `target/dev-optimized`.
`run-game` runs that build and passes every argument after the task name to the game.

- `--root <path>` names the game tree: an installation with archives (Anomaly), a directory of volumes, or loose
  `gamedata`, mounted as the tools mount it (`GameFileSystem`). Without it the tree is the directory holding
  `xrf-game.exe`, so the extracted archive plays from an installation's root. The tree stays mounted, its configs,
  materials and audio kept (`GameHost`), for every game the run starts.
- `--start <spawn>` starts a new game at once from `spawns\<spawn>.spawn`, as the console's `start <spawn>` does; a
  spawn is named, never a path. The level is the one the spawn's actor stands on, and the game refuses a spawn with no
  actor. Without `--start` or `--replay` the game opens on its [menu](#the-menu) and no game runs until `start` starts
  one.
- `--mode walk|fly` plays on foot over the level collision (the default) or flies a free camera, in every game the run
  starts.
- `--seed <number>` keys every random draw of the `--start` game, so the same seed starts the same game. Without it a
  seed is made from the clock and logged.
- `--preset <name>` starts from a settings preset; `--set <path>=<value>`, repeatable, overrides one setting for this
  run without saving it.
- `--record <file>` records the `--start` game; `--replay <file>` replays one on the same tree, taking spawn, seed and
  mode from the recording, and with `--record` records it again ([Recording and replaying](#recording-and-replaying)).
  `--replay` with `--start`, `--mode`, `--seed` or `--record` naming its own file is refused, and so are `--seed`,
  `--record` or `--paused` with no game started, and `--fast-forward` or `--exit-at-end` with no replay, by the rules the
  bridge's `game_start` applies (`GameLaunchOptions`, filled by `GameArguments::check`).
- `--fast-forward` steps the `--replay`'s ticks back to back, sounds and shot flashes left out, then plays on at the
  game's rate; `--exit-at-end` ends the run at the replay's end, exiting 0 when it passed or was recorded again and 2
  when it parted from the recording.
- `--paused` starts the `--start` or `--replay` game paused at the first tick, still drawing, until `pause off` or
  the Pause key runs it or `step` runs some ticks; with `--replay` the recording is stepped through from its start.
- `--mcp` starts the control endpoint on standard input and output, as the
  [xrf-game-mcp](../xrf-game-mcp/README.md) bridge starts the game; the game quits when its input ends
  ([xrf-game-endpoint](crates/xrf-game-endpoint/README.md)).
- `--listen` starts the endpoint for a game started by hand: it listens on a loopback port and writes `attach.json`
  (port, token, process) to its own directory, removed on exit. The bridge `game_attach` reads it; a bridge leaving
  quits nothing and releases what its input held. Ignored with `--mcp`. Without `--mcp` or `--listen` the game reads
  no input and opens no port.
- `--window-input on|off` (default `on`) sets whether window keyboard, mouse and gamepads play. `off` leaves only the
  endpoint input, so an agent-driven pose holds whatever reaches the focused window ([Window input](#window-input)).
- `--export-shaders [directory]` writes the shaders compiled into the game as `.wgsl` files, to `gamedata\shaders\xrf`
  under the tree when no directory is named, and quits.

### Shader overrides

The renderer's shaders are compiled into the game, and the archive also ships their sources in
`gamedata\shaders\xrf`. When the tree mounts, the game reads that directory through the tree as it reads any game file
(`ShaderOverrides` in [xrf-renderer-host](../../crates/xrf-renderer-host/README.md)). A file whose text differs from
the compiled copy replaces the module of the same path, and a file the renderer has no module for is warned of and
ignored. Overrides compile with every runtime check on. A module whose overrides fail to compile, or whose bindings no longer match the game, draws from its compiled
copy and logs a warning naming the files. `--export-shaders` writes the compiled sources a build reads.

### Keys

The cursor is grabbed for mouse look at `input.sensitivity` (0.0025 rad per count). Keys come from the tree
`configs\default_controls.ltx` (`GameControls`, `bind` and `bind_sec` lines read as SDL key names by `GameKeyNames`),
or Call of Pripyat defaults when absent:

- W, S, A, D move; Space jumps (rises in flight); Left Ctrl sinks in flight; Left Shift walks (flies faster); X toggles
  sprint.
- Q and E lean left and right while held (`llookout`, `rlookout`), or toggle with `input.lookout_toggle`.
- F takes the item looked at (`use`): the free-standing takeable item within 2 m of the eye nearest the view ray, at
  most 1 m off it, unless a solid face stands between (passable ones, as bushes, are seen through). G drops the
  item in hand half a metre ahead (`drop`).
- F on an open box or a dead stalker or trader the crosshair meets within 2 m, before a wall or a living creature,
  searches it, over an item: a body by its bone shapes, a box by a 1 m ball. The search window lists what the
  player carries beside what the holder keeps, with buttons to take, put and take all, each sent as the console's
  `take` and `put` are. It closes once the holder is out of reach or the search rule refuses it.
- 1 to 6 take a slot in hand or put it away (`wpn_1` to `wpn_6`). With a firearm drawn, the left mouse button holds
  the trigger (`wpn_fire`), the right one the sights (`wpn_zoom`), R reloads (`wpn_reload`), Y reloads with the next
  ammo type (`wpn_next`), and 0 and 9 turn the fire mode forward and back (`wpn_firemode_next`, `wpn_firemode_prev`).
  A binding names a mouse button as `mouse1` to `mouse5` (left, right, middle, back, forward).
- F1 to F4 use what quick slots 1 to 4 name (`quick_use_1` to `quick_use_4`): the first item of the section with a
  use left on the belt, then in the ruck. Console `quick <1-4> <section|none>` names a slot, `quick_use <1-4>` uses it.
- I opens the inventory window over a game played (`inventory`); I again, Escape or the menu closes it. It lists the
  weight carried, the quick slots and every item, with buttons to use, drop or put an eatable in a quick slot, each
  sent as the console's inventory commands are. The game runs on under it, as in X-Ray.
- N switches between walking and flight, like noclip.
- F12 takes a screenshot (`bind screenshot kF12`).
- Grave opens the console drawer; F10 toggles tools mode.
- Escape closes the drawer, else leaves tools mode, else closes the inventory or search window, else closes the menu,
  else ends a free camera flight, else opens the menu over a game played. It does nothing while a game loads.
- Pause/Break pauses or resumes the game whatever holds the keyboard, and opens no menu.

Player bindings (`input.bindings`, `input.bindings_secondary`, set by console `bind` and `bind_sec`) are laid over the
tree keys (`GameBindings`), and the settings file keeps only those. Every key the game reads directly is named on
`PlatformScancode`.

### HUD

The overlay, the one UI overlay the view takes (`GameOverlay` over `xrf-game-overlay`'s host), paints the player's HUD
under the tools: `GameHud` builds `xrf-game-ui`'s `UiHud` from the frame and lends it through the host's
`OverlayContent` seam, in one `GamePlayerOverlay` with the open inventory or search window (`GameInventoryWindow`,
`GameSearchWindow` over `GameFrame.searchable`), whose clicks the game takes after the build. With a firearm drawn:
X-Ray's wire crosshair at the centre from `[hud_cursor]` (`GameCrosshairConfig`; hidden down the sights, its gap opened
by the player's dispersion as the world lens shows it), and bottom right the rounds loaded and carried, the fire mode
(`A` or the shots a pull fires) and the ammo section.
Always, bottom left, the player's condition from the frame (`GameConditionFrame`) as `CUIHudStatesWnd` reads the actor:
bars of health (marked while it bleeds past X-Ray's 0.01), stamina, satiety and radiation, under the lasting effects
with their stacks and whole seconds left. Bottom centre, the quick slots naming a section (`GameQuickFrame`), each its
number, section and how many of it the player holds. It shows on the actor's own view only, never over the menu or a
load. Console `weapon` prints the same weapon with its state, motion and dispersion, and `weapon <action>` works it as
its keys do.

## Profiling

The `tracy` feature makes every scope a Tracy zone through [xrf-profiler](../../crates/xrf-profiler/README.md);
`tracy-memory` adds allocations with call stacks, for memory, not timing. Both use the `tracy` profile (release with
line tables, in `target/tracy`):

```powershell
cargo make build-game-tracy
cargo make run-game-tracy --root <tree> --start <spawn>
cargo make run-game-tracy-memory --root <tree> --start <spawn>
```

Connect Tracy 0.14, then run. Switching features rebuilds in the same directory. Threads keep their names
(`xrf-game-loop`, `xrf-game-open`, renderer and pool threads), and scopes are coarse, none per object:

- loop thread: `loop tick` (without sleep), `loop step`, `obstacles`, `movement`, `physics step`, `game time`, `alife`
  with `alife switch`, `alife schedule` and `alife hooks`, `read ahead`, `game frame`, and `loop observer` and `state
  digest` while recording or replaying;
- main thread: `main iteration` with `main wait`, `main events`, `main flow`, `main console`, `main layers update`
  (with `main snapshot read`) and `main draw` (with `overlay draw`, `devtools panels` and `overlay build`);
- load: `load tree`, `load level`, `load new game`, `load physics`, `load audio` and `load level source`.

Without the feature the scopes compile to nothing.

## Console

Grave opens the drawer. A line is a command with arguments, or a dotted setting path alone to show it or with a value
to set it, as in X-Ray ([xrf-game-console](crates/xrf-game-console/README.md)); the bridge `game_console` runs the
same lines.

- `help` lists commands; `help <command>` shows its syntax and the values of each word (`help draw`:
  `kind: squads, smarts, switch, graph, volumes`, `switch: on, off`); `help <setting>` shows its value and accepted
  values (`GameSettingDescription`). An unknown name is refused with the nearest names.
- Tab completes command and setting names, then words from the same lists `help` shows (`draw s` offers `squads`,
  `smarts`, `switch`). Each list is declared once on its command (`GameDrawKind::ALL`, `GameDebugView::ALL`,
  `DevtoolsPanelKind::ALL`, `GameScreenshotKind::ALL`, `GameConsoleSwitch::ALL`), and a test runs every completion
  through the console.
- A command that changes the game sends the loop a `GameCommand` and answers once a tick takes it, or with
  `Not taken: <reason>` when refused (a replay dropping live commands, a stopped loop, or a state refusal such as a
  time factor not above 0). While paused it answers at once `Taken once the game steps again`.
- `set_patrol_path <id> <patrol> [continue|stop]` walks an online creature along a spawn patrol, or a squad with its
  other members in a file behind its first ([xrf-game-navigation](crates/xrf-game-navigation/README.md)), and
  `set_patrol_path <id>` stops it; `patrol_list [count]` lists the patrols of the actor's level, nearest first.
- A command that shows state (`status`, `alife_status`, `hooks`) asks the loop for a `GameRead` (`read/`), run
  between two ticks and described on the main thread.
- A line not answered in 20 s (`GameConsoleFlights::ANSWER_DEADLINE`, under the bridge 30 s) is answered
  `No answer came in 20 s: the game did not answer the line`, so a hung loop never hides later lines.
- Every line is logged at debug under `xrf_game::console::line` with who ran it.

## Window input

`GameWindowInput` (`input/`) owns whether window input plays. `--window-input` sets it at start, and console
`window_input [on|off]` changes it (alone it shows the state); the drawer, the tools General menu and the bridge
`game_console` all run that line. Play drops window keyboard, mouse, gamepad and focus events in one place
(`GameWindowInput::filter`). The switch is presentation only: it sends the loop nothing, is never recorded, and works
paused and during a replay.

Turned off, every layer releases what it holds (the player layer sends `ReleaseAll` when the actor holds a key), the
cursor is freed, and a notice in the top right says how to get input back. Only the window close and the takeover chord
Ctrl+Shift+F10 (`GameWindowTakeover`) still reach the game. The chord runs `window_input on`, is kept from every layer
(so it never toggles tools mode as F10), and cannot be pressed by bridge input. The status read reports `windowInput`.

## Free camera

`GameCameraManager` (`view/`) owns what the view follows (`GameViewTarget`): the actor eyes, or a free camera flying
apart from the actor. The view provider (`GameViewProvider`), the readout, the bridge status and `pose`, sector
streaming, the sound listener and the inspector pick all follow it. A-Life switching, the actor record and the actor's
sounds stay with the actor, so objects past the offline distance from the actor are not drawn however far the camera flies.

- `free_camera [on|off]` (no argument toggles) starts a flight at the current actor view, so nothing jumps, or ends it.
  It has no key; the tools View menu runs the line, Escape ends the flight, and the bridge uses `game_console` or `pose`
  with `camera: "free"`.
- While flying, movement bindings fly the camera (`FlyMode`, starting at `noclip` speed), the mouse turns it without
  roll, and the wheel doubles or halves speed between 0.5 and 160 m/s. The actor is sent nothing except a `ReleaseAll`
  of keys held when the flight began.
- A flight (`GameFreeFlight`) flies straight from its last change, so the render thread computes it per frame without
  writing; it flies while paused and during a replay. The readout shows `Free camera · 10 m/s`.
- `goto <id>` places the free camera 4 m from the object along the ground, 2 m up, looking 1 m over its feet
  (`GameConsoleCamera::go_to`, `GameGotoRead`); a held object goes to its outermost holder. An unknown id or an object
  on another level is refused. It sends the loop nothing.
- `pose <x> <y> <z> [<tx> <ty> <tz>] [free]` is the bridge pose as a line (`GameControlPose::stand_camera`, bounds from
  `GameRequestKind::check_pose`): the actor pose is a recorded command answered at the tick that takes it; `free` moves
  the free camera at once. Without a target it keeps the view facing.

### Actor view

The actor eyes lean with the frame's lean (`GameFrame::lean`, `MovementCamera::leaned`), interpolated like the
position. Only the drawn view (`GameCameraManager::get_drawn_camera`, read once a frame by the view provider) carries
the camera effects (`view/camera_effects/`), run by presentation and never by the loop; every other reader gets the eyes
without them.

- The head bob (`GameHeadBob`, `CEffectorBobbing`, settings from `[bobbing_effector]`) lifts the eye and sways the view
  while the keys move the actor, fading in and out over a fifth of a second, with the run settings running or
  sprinting, the walk settings otherwise, and three quarters crouched.
- A move starting on the ground (sprint, strafe, forward, back) plays its `anims\camera_effects\actor_move` animation
  once (`GameCameraAnimation`, `CAnimatorCamLerpEffectorConst`) at the push's share of 70 m/s², one at a time; a move
  the tree has no animation for plays none (Anomaly ships the strafes alone).

## Pausing and stepping

The loop pauses by named reasons (`xrf-game-loop`); the game uses `GamePauseReason::DEVELOPER` and `MENU`, each
released only by its own asker.

- `pause [on|off]` (no argument toggles) holds or releases the developer pause (`LoopPace::is_still_by`).
- `step [ticks]` (default 1, at most 360,000) runs that many ticks at the tick rate, then pauses (`GameConsolePace`).
  A pause during a step stops it (`Step to tick 4300 stopped: paused at tick 4210`); `pause off` ends it and runs.
- The Pause key, the menu bar Time menu and the weather panel Pause and Step run these lines; the menu holds its own
  reason ([The menu](#the-menu)).

While paused, A-Life, physics and game time stop; the view holds at the latest tick and the fed day holds at rate 0
(`GameViewProvider`). Drawing, panels, console and sound go on. The player layer sends the loop nothing and releases
held keys as the pause begins. Every release of actor keys reads what the actor holds as the loop took it, the latest
frame `held` with unsent inputs over it (`GamePlayerHeld`), so a release while standing sends and records nothing.
Losing focus never pauses. Pauses and steps are not recorded and are not part of `GameState` or a digest. The readout
shows `Tick 4210 · paused` or `Tick 4203 · stepping to 4210`.

## Tick and main thread costs

The loop times every tick and publishes the figures beside its pace (`LoopSnapshots::get_timings`,
[xrf-game-loop](crates/xrf-game-loop/README.md)): the whole tick without sleep, the step, each system span
(`GameState::SYSTEMS`: `obstacles`, `movement`, `patrol`, `navigation`, `locomotion`, `physics step`, `game time`, `alife`, `read ahead`) and frame assembly, with
latest, mean and worst over the last second, plus how late ticks began. `GameTickTimes` (`timing/`) formats all views of it: the readout line
(`Loop  0.42 ms · worst  1.30 ms · late  0.90 ms`, then `· 2 late` when any tick was late), the graphics panel Loop
ticks table, console `tick_times`, and status `loop`. Timing never reaches the state, a recording or a digest
(`src/tests/game_recording.rs` reaches the same digests timed and untimed).

The main thread times its own work, always on and kept on that thread (`GameMainTimes`, `timing/`): each iteration
without the event wait, split into `events`, `flow`, `console`, `layers update` and `draw` (`GameMainLap`), wakeups per
second, and each overlay build split into game side, egui run and tessellation, with builds per second. Windows
end by the clock about every second (`GameMainWindow`). It feeds the readout line
(`Main  0.42 ms · worst  1.30 ms · build  0.90 ms ·  128 wakeups/s`), the graphics panel Main thread table, console
`main_times` (which answers even while the level opens), and status `main` (`spans` and `builds` with `lastUs`,
`meanUs`, `worstUs`, plus `wakeupsPerS` and `buildsPerS`; figures are `null` until known).

## Drawing in the view

Developer tool drawing goes through `GameDrawing` (`draw/`) to `GameDrawView` (renderer selection, overlays and helper
options), sent only on change and never to the loop or a recording.

- The inspector outlines its object by slot until a read finds it gone or the panel closes. An object nothing draws
  (offline, held, no object visual) gets an amber disc and a 2 m tick at its read position.
- While the view follows anything but the actor, a cyan 30 m post and a 2 m ring mark the actor feet.
- `draw [kind] [on|off]` and the View menu switch kinds, all off at start and never saved: `squads` (magenta with a
  member online, dim purple without, a line to the smart terrain), `smarts` (blue 15 m posts), `switch` (green and red
  rings at the online and offline distances around the actor record, a point per switching object), `graph` (game graph
  vertices and edges, depth-tested), `volumes` (smart terrain, restrictor, anomaly and level changer helpers) and
  `ladders` (each ladder's box in yellow, a white line out of its climbing side and white points at its climbing
  points). A
  `GameDrawRead` snapshot feeds them four times a second while any is drawn; the status reports `drawn`. No labels: the
  renderer draws no world text.
- `debug_view [view|off]` and the View menu show a renderer debug view instead of the normal picture (`GameDebugView`,
  list `ALL`; the menu offers AI map missing links, high and low cover, albedo, normals, light, cascades and overdraw,
  the console the rest; FSR targets are left out). AI map views read the map uploaded at level open. The readout shows
  `Debug view: AI map: missing links` and the status reports `debugView`.

## Screenshots

Console `screenshot [clean|tools]`, the screenshot key (F12 by default, `input.bindings.screenshot`), the menu bar
General menu and the bridge `capture` take one.

- `clean` (the default) is the world alone, redrawn by `RenderCommand::Screenshot` without overlays, outline, helpers
  or the egui overlay; a debug view shows, as it is the picture. `tools` is the presented window frame
  (`RenderCommand::Capture`).
- The key takes `tools` in tools mode, `clean` otherwise, and nothing while the drawer is open. It works paused, from a
  free camera and in a replay. While the level opens the console answers that no game runs.
- `GameScreenshotWriter`, one thread (`xrf-screenshots`), waits up to 10 s for the frame, encodes and writes it, so the
  main thread never waits. At most eight shots wait; more are refused with a reason.
- Files are `ss_<date>_<time>_(<level>).png` in local time under `appdata/screenshots/`, bridge captures
  `capture_...` under `captures/`. A file is staged and hard-linked under the first free name (`-2` and on within a
  second), so nothing is replaced or left half written.
- The PNG is tagged sRGB and carries `GameScreenshotMetadata` as JSON in an `iTXt` chunk under `xrf-game`. Player
  shots use the balanced compression level (13.7 MB for a 4K Zaton frame in 1.7 s), captures the fast level (17.3 MB
  in 44 ms; `GameScreenshotPlace::get_compression`).
- The line answers once the file is written; a key shot is toasted. The writer logs under `xrf_game::screenshot`. A
  shot sends the loop nothing and is never recorded.

## Control endpoint

`GameControl` runs with `--mcp` or `--listen` as the topmost layer. Each frame it settles, in order: the level `ready`
once, input requests whose input ran out, waiting requests whose answer came or timed out, every endpoint message
(checked by `GameRequestKind::check`), then waiting requests again. Unanswered requests fail when play ends, and a
failure is answered with its reason alone.

- Input (`GameControlInput`) plays agent input to every layer as window input and answers once its last step has run
  (`GameInputSteps`). A bridge leaving releases every key and button it held, drops undelivered input and unanswered
  requests, and the next bridge starts with nothing held.
- `pose` (`GameControlPose`) moves the actor through a loop camera command, refused during a replay, or with
  `camera: "free"` the free camera at once, paused or replaying.
- `wait` (`GameWait`) waits for a tick, ticks or game seconds from the latest frame, a log record holding a text
  (a `LogWatch` on the logger, without console echo), or the flow standing at a stage (`menu`, `loading`, `playing`,
  `GameFlowStage`), within its own timeout. It fails at once when the loop is paused short of a tick or time goal, or
  stopped. A goal met before its `console` line answered is held until it does.
- `capture` takes a [screenshot](#screenshots), `tools` unless `clean` is asked, into `appdata/captures/`,
  answering `path`, `widthPx`, `heightPx`, `sizeBytes` and `metadata`.
- `console` and `quit` run a line and quit. A console line, loop read or capture waits at most 35 s, past the bridge
  30 s.
- `read` (`GameControlRead`) answers as JSON what a developer panel shows (`GamePanelContext`): status, A-Life, an
  object, a find (`GameFindRead`, also console `find <text> [count]`: name, section, class or story id holding the text,
  ASCII case ignored, or the id; actor-level objects nearest first, then by id, with `moreMatched`), A-Life events
  (`GameAlifeEventsReading`, newest `rows` after `after_tick`), frame, weather (`GameWeatherShown`) and sound (a
  `GameSoundRead` at most four times a second).

The status read joins the loop read (tick, time of day, actor camera, A-Life) with `GameStatusShown`: the presentation
status below and readout measurements (commit and private working set, `loop` and `main` times in microseconds). It
reports `flow` and `menuOpen` (`GameStatusFlowReading`, all it answers while no game loop runs), view, window input,
drawn overlays, debug view, `isReplaying`, `simState` (`running`, `paused` or `stepping`, `pauseReasons`,
`untilTick`), `seed`, `weatherCycle`, `gameElapsedMs`, `tools`, `recording` and `movement`
(`GameMovementReading` from the last two frames: `mode`, `isNoclip`, walking `stance`, `gait` and `isOnGround`,
`speedMPerS`, `held`). The loop `tick` may be one ahead of the latest frame `gameElapsedMs`.

Every reading (each `...Reading`, and the `pose`, `wait` and `capture` answers) follows one rule, held by tests:

- every field is present; an unknown value is `null`; a list is always a list;
- a reason for an absent value is a string field named with `Absent` beside it (`reportAbsent`, `gpuTimeAbsent`), `null`
  when present; a frame read names the `sections` it answered, unasked ones `null` without a reason;
- every number in the game views names its unit (`positionM`, `headingDeg`, `worstUs`, `committedBytes`, `widthPx`) or
  is a count, id, tick or ratio. This holds for the renderer's and the world's reports a reading carries too: where
  their serde names carry no unit (frame `phases`, `groups`, `passes`, `particles` and `memory`, the weather report,
  the sound report), the reading goes through a game view that names it (`updateMs`, `gpuTimeMs`, `totalBytes`,
  `timeOfDayS`, `timeOfDayMs`, `distanceM`), leaving the desktop app's serde as it is. Only the weather report's
  `current` mix keeps the keyframe's own names.

`GamePresentationStatus` (`read/presentation_status/`) is built once on the main thread (`GamePresentationStatus::read`)
and holds presentation state: the flow stage and whether the menu shows, the running game (level, seed, `LoopPace`,
weather cycle, latest frame, record or replay file), the view (view target, camera, overlays, debug view), tools
(mode, open panels, inspected object, drawer) and window input. The status read, capture metadata and the developer
readout all render it, so shared facts come from the same field. It sends the loop nothing and is never recorded.

## Developer tools

`GameDevtools` holds the tools menu bar, console drawer with log records, frame and camera readouts, open panels,
toasts for tool lines while the drawer is closed, the loading view and the [menu](#the-menu). Tools mode is toggled by
`tools [on|off]`, which F10 and Escape run; while it is on, the drawer is open or the menu shows the layer holds
keyboard and mouse.

`panel` lists panels and `panel <name> [on|off]` opens, closes or sets one; the open set (`GamePanels`) is forgotten at
exit. Each panel has a source (`GamePanelSource`, in `GamePanelSources`) that fills it only while open and releases its
reads while closed.

- `graphics` (`GameGraphicsPanel`): frame times, loop and main thread tables, frame report phases, passes, sizes,
  counts, memory and render graph, and render, view and upscaling settings edited through console lines.
- `alife` (`GameAlifePanel`): A-Life state, last update, the 50 nearest online objects and squads (read at most four
  times a second, one in flight, `GamePanelRead`), and the 50 newest history events. Clicking a row inspects it.
- `weather` (`GameWeatherPanel`): day and weather state, the report mix, and controls for cycle (cut or fade), effect,
  pause, steps of 1, 10 and 100 ticks, time of day and time factor, each run as a console line. Time controls are
  disabled with no game or during a replay.
- `inspector` (`GameInspectorPanel`): one object as the registry holds it (`GameInspectRead`), read four times a second
  while open, a creature's with what weighs its hits (`GameInspectDamageModel`, from `Health::get_damage_model`), which
  `game_read` `object` gives as `damageModel`. Console `inspect <id>`, an A-Life row click, or a left click on the view
  in tools mode (`GamePickView`, `RenderCommand::Pick`) selects it.
- `audio` (`GameAudioPanel`): the world sound report joined with the audio scene description (`GameSoundRead`, at most
  four times a second, each half under 0.2 ms on Zaton): volumes, listener, voices loudest first, music with track
  picks (`set_music <track>|auto`), ambient channels, mixer refusals and gains, and acoustics.

The menu bar (`GameMenuBar`) has General (Save settings, Window input, Screenshot, Screenshot with tools, Quit), Panels,
Time (Pause, Step 1, 10 and 100) and View (Free camera, every `draw` kind, every offered debug view). Each item runs its
console line as the tools source (`GameConsoleSource::Tools`). Lines run by anything but the drawer are built by their
command module (`create_*_line`), and one test runs every built line through the console.

### The menu

`menu [on|off]` (no argument toggles) opens a centred window over the game played, holding it paused under
`GamePauseReason::MENU` beside the developer pause, and closes it releasing only its own hold. With no game the menu
always shows, over the clear colour; while a game loads it does not, and `menu` is refused. Over a game it offers
Resume (`menu off`), New game (`start all`), Stop game (`stop`) and Quit, over the level dimmed; with none Start
(`start all`) and Quit (`GameMainMenu`). Each button hints its line and runs it as the menu's source
(`GameConsoleSource::Menu`), toasted only on failure. Tools mode hides the window, and the drawer, console and F10 work
over it. A game that does not open leaves the menu with its error toasted (`GameFlow::take_failure`) and logged. The
menu is presentation: its hold sends the loop no state command and is never recorded.

## Weather and music

Weather is presentation only, never stepped, recorded or saved (`weather/`). The load reads the level environment; the
running game keeps the names (`GameWeatherNames`: offered cycles, every cycle and effect) and the last request
(`GameWeather`), and plays the first offered cycle when the level is shown. Console `weather`, `weather_list`,
`set_weather` and `set_weather_fx` act through `GameWeatherView` under one short world lock.

Level music follows the world schedule. `music`, `music_list` and `set_music <track>|auto` read and steer it through
`GameSoundView` (`World::command_music`); they work during a replay and are never recorded.

## Interactive grass

Grass bends around the camera, the creatures walking near it and the player's shots, as monolith's grass benders do;
presentation only, never stepped, recorded or saved. `GameObjectProvider` lists each drawn creature that walks and has
not died, and the player hud hands over the shots fired since the last frame, each 1.5 m ahead of the eye, both in the
one `WorldObjectFrame` it fills per frame; xrf-world keeps the slots and their animations. `view.grass.bending.*` sets
how the grass bends: on, whether the camera bends, the radius and horizontal and vertical strengths. `world.grass.*`
sets what bends it: the number of benders, the distance creatures and shots bend within, and a shot's strength and
radius.

## Architecture

Data lives for the run, the game or the level:

- run: the app (`GameApp`: window and renderer) and `GameHost` (tree, configs read once, game materials, audio
  server);
- game: `GameProgress` (seed, `GameTime`, object registry, A-Life, player object), player movement, and the hooks
  resolved at start (`ResolvedHooks`, `src/script/`: each system's typed hooks holding its default, the before-hit
  guards, callbacks and binders scripts bind by monolith's names) with the callbacks scripts set on objects;
- level: `GameLevelState` (physics world, the obstacles online props and creatures stand as in it, game graph level,
  navigation grid, levels entered before it) and the world view. `GameCommand::ReplaceLevel` hands the loop a level
  built beside it (`GameLevelLoader`); the player arrives where X-Ray's `jump_to_level` puts it: the level's game vertex
  nearest along the graph's edges from the vertex it stands on, searched to 6,000 m of path, else the one nearest in a
  straight line (`GameGraph::find_level_arrival`), standing on its level point facing angle zero. A level the graph
  cannot reach is refused (`GameLevelError`).

Console `jump_to_level <level>`, completed from the graph's levels, holds the loop (`GamePauseReason::LOAD`) while
`GameTravel` reads the level for the world and the simulation on its own thread under a loading view (Level, Physics,
Streaming); the level is sent to the loop, entered at one stepped tick, then shown (`GameRunning::show_level`, with its
weather), and the hold ends once it streamed in. A replay entering a level holds the same way while the world reads it,
noticed from the frame's `level_entered`. A level that does not read or is refused leaves the game where it stood.

Console `start <spawn> [seed]` and `--start` (or `--replay`, from its header) build a `GameLoadRequest`, and `GameFlow`
starts it, stopping any game first; console `stop` goes back to no game. Stopping drops the game and its level: the
loop and its thread, the world's level and view provider, and the load waiting on the renderer; the host, window,
renderer and its pipelines stay. A game that does not open is logged and leaves no game, unless the bridge started it
with `--start`, which ends the run. The load runs on its own thread (`GameOpening`), mounting the tree first in the
run's first load, while the main thread starts the app and draws the loading view; `GameFlow` moves from Loading to
Playing once the level has streamed. `GameSession` opens the level, sound (`GameSound`: Steam Audio from the install's
`bin/`, which the build script stages in `target/<profile>/bin/`; dry without it), world view and a new `GameState`:

- objects from `spawns\<spawn>.spawn` in the registry (`xrf-game-objects`), with the spawn actor as player, read once
  with the game graph and patrols (`GameFileSystem::read_spawn`, `GameSpawn`); the level is the actor's game vertex's
  (`GameSpawnStart`), and a spawn with no actor is refused;
- the player record teleported to the opened level before the first frame, on its nearest game vertex and the AI map
  node under it (`GameState::teleport_player`);
- A-Life (`xrf-game-alife`) from `[alife]`, switching objects around the player, and the day clock from `start_time`
  and `time_factor` (`GameClock`);
- configs through `GameConfigs` (`xrf-game-config`, DLTX overrides applied, `system.ltx` resolved), logging unreadable
  values with file, section and key;
- simulation start squads (`xrf-game-simulation` `SimulationStart`) keyed by the seed;
- the physics world (`xrf-physics`) from `level.cform`, passable materials left out, built in parallel. Anomaly `zaton`
  opens in about 1.9 s with 157,722 of 2.5 million faces passable and 393 squads of 937 members (seed 7);
- obstacles (`xrf-game-collision`): each step before movement, online props stand still in their visuals' shells and
  living creatures in their sections' capsules, so the player stops at boxes, items and stalkers; the shells of the
  online props' visuals are read as the game opens, and every object keeps its visual in the registry;
- read ahead (`GameState::read_ahead`, after A-Life): every half second, the hitbox sets and shells of objects within
  A-Life's online distance and 60 m of the player start reading on the run's pool, so an object coming online waits
  on no file; one needed before its read ends is read at once, so no result depends on the read's timing;
- death loot (`xrf-game-death`, `ResolveSystem::Death` after Health): each stalker the tick killed, the player aside,
  keeps, wears and releases what it held and takes its community's drops by `managers\drop_manager.ltx`, through the
  `death.loot` hook; its custom data (`GameCustomData`: the packet's, else its section's file, every such file read
  once at the start) and community (by its specific character) are known before play, so a death reads no file, and a
  tree without the drop file leaves the dead as they were. Then each body is registered as a corpse
  (`GameStores.corpses`) unless it has a story id, holds a kept item or `death.can_release` refuses it; past
  `max_body_count`, the farthest beyond `min_distance` that lay `idle_after_death` are released
  (`managers\release_body_manager.ltx`). A level entered forgets the corpses.

`GameRun` starts the load, then the app through `xrf-game-platform`, the view (`GameView`: render queue with the
pipeline cache, world, full-window viewport) and the game loop.

Each tick the loop publishes a `GameFrame`: player camera and teleport count, held actor input, feet, day, and online
object poses in id order with their own teleport counts (`GamePose::teleports`). Frames are never digested. One-off
happenings are events (`GameEvent`): player movement, the sounds the loop chose for it (`xrf-game-sound`), played by
`GameSoundCues`, the firearm's doings and rounds, the level faces bullets meet (`xrf-game-ballistics`, logged), and
A-Life switches, kept in a bounded
history (`GameAlifeHistory`, `read/events/`, the last 5,000) for the A-Life panel, the bridge `events` read and
`alife_events [count]`. After each command and each system step the loop calls `GameState::apply_deferred` (and
`GameState::release` calls it too), which hands the registry's `ObjectLifecycle` (created, released, online, offline)
to every system's `apply_deferred`; each field is named, so a new table does not build until it handles the lifecycle.

The control rotation is presentation state (`GameControlRotation`): the mouse turns it at once on the main thread, the
view provider reads it each frame (`GameViewProvider`), and the loop gets the heading once per changed frame
(`MovementCommand::Face`). The player's recoil comes back as `GameEvent::Kick`, which turns the control rotation
(never in a replay, whose headings carry it), so the next heading sent carries it. A turn reaches the view in 5.7 ms
at the median and 11 ms at p90 on Zaton. The view position, like the day, is interpolated a tick behind
(`GameCameraManager::get_actor_camera`), holds at the latest tick when the next is late, and jumps at once after a
teleport, so a pose never sweeps across the level.

The main thread plays through a chain of layers (`GameLayers` of `GameLayer`), topmost first, over the shared
`GameLayerContext` (window, view, settings, console, flow):

- `GameControl` with `--mcp` or `--listen` ([Control endpoint](#control-endpoint));
- `GameDevtools` ([Developer tools](#developer-tools));
- `GamePlayerLayer`, the game itself (`GamePlayerInput`): the mouse turns the control rotation and bound keys become
  movement commands, or fly the free camera. It sends nothing while loading, paused or stepping, and plays the loop
  events each frame. A refused player command (`GameLayerContext::send_player`) changes nothing; a stopped loop ends
  play.

Each frame `GamePlay` waits for events until a layer is due (`GameLayer::get_due`) or another thread wakes it
(`PlatformWaker`: loop frames, load progress, endpoint requests, level ready), so the main thread runs about 130 times
a second in play and 30 otherwise, and takes a request within 0.1 ms. It offers events down the chain until one is kept
(`GameInputReply`), advances the flow and layers from the top, and draws from the bottom. A layer that seizes input
makes the layers below release theirs and frees the cursor (`GameCursor`). Unkept events go to the window: close,
resize, and Escape to open the menu over a game played. A new layer is its type plus a `push` where `GameRun` builds
the chain.

Every command sender (console, bridge `pose`, player) goes through `GameLoop::send` (`GameRunning::send`) or
`send_answered`, which report why a command is not taken (`LoopError`). The state answers at the tick that takes a
command (`GameError`, by system), heard only by `send_answered`.

The context owns the settings store (`GameSettingsStore`) and lends it to the console a line at a time. `GamePlay`
applies changed settings once a frame by group: view groups to the renderer, input to the running game, which rebinds
its keys, and audio volumes to the mixer (`GameRunning::set_volumes`). Changes are saved on quit.

The loop chooses the sounds of steps, jumps and landings (`xrf-game-sound`, through its hooks); presentation
only places them: the viewed actor's own steps from the listener at the first-person step volume, the rest where the
loop put them (`GameSoundCues`). They reach the level sound over a one-shot sound channel (`xrf-world`
`WorldOneShotSounds`): the main thread reads a sound file on first use and queues the sound, and the world starts it
next frame without taking the world lock, which the render thread holds for about 65 µs a frame on Zaton (0.3 ms at
most). While the loop stands still the view provider holds the level's sound (`WorldHostView::is_sound_held`): music,
ambience and what plays fall silent and go on where they stood.

A faulted or stopped loop ends the run with its reason. On quit the game stops the loop, detaches and stops the view,
then drops the window. The exit line says why it ended (`GameQuitReason`): the window closed or the system asked, a
`quit` line and where it came from, the bridge's `game_quit` (an attached game) or its ended input (a game it
started, quit or left), or a shader export.

## Recording and replaying

`--record <file>` writes a session as the loop steps (`GameRecorder`, a loop observer), one JSON value per line
(`GameRecordingLine`): the header (`GameRecordingHeader`: format version, spawn, seed, mode, tick rate), each command
with its tick (`GameRecordedCommand`), a state digest every hundred ticks, and the end tick. Lines are flushed with each
digest, so a crash loses at most a second.

`GameStateDigest` hashes the tick, then what `GameState::write_saved` writes: the world (registry, player, seed and
every store), the game's progress and the level's place on the game graph with its entry count, fed to
`xrf-game-objects` `StateHasher` through `DigestWriter`. Each part is archived from its declaration and the rest of the
state is named there with why a save leaves it out, so a new field does not build until it is placed. Physics is
covered through the player it moves, hooks and script callbacks hold functions (what scripts keep per object,
`ScriptStores`, is saved), and A-Life's reports are not step state. A test (`src/tests/game_state_digest.rs`) pins the
digest of a fixed flight; when it moves, kept replays are recorded again with `--replay <old> --record <new>`.
`state_check` writes every saved part as a save of its own and reads it back strictly on the running level.

`--replay <file>` opens what the header names on the `--root` tree (`GameReplay`), steps the recorded commands with
live input dropped and the view facing as recorded, and compares each digest (`GameReplayCheck`). The log reports
`The replay followed its recording to its end at tick N: all M state digests matched`, or the tick of the first
mismatch. Input resumes after the end. With `--paused` the replay starts held and is stepped with `step`; a command
sent while paused is recorded at the tick that took it.

`--replay <old> --record <new>` records the replay again: the same header and commands, this build's digests, ended at
the replay's end (`GameRecorder::ending_at`) while the game plays on. The check beside it logs a parting as information,
naming the tick a change to the state moved the digests by. `--record` naming the replayed file itself is refused.

`--fast-forward` steps the replay's ticks back to back (`LoopSession::is_fast_forward`) instead of each at its instant,
and from the replay's end the loop's clock runs from that moment. Many such ticks pass in one frame, so presentation
plays none of their sounds or shot flashes (`GameLoop::is_fast_forwarded`), keeping their log lines and A-Life history.
The check hands its verdict (`GameReplayVerdict`) to the main thread, and with `--exit-at-end` the run ends there
(`GameRunEnd::Replayed`), exiting 0 when the replay passed or was recorded again and 2 when it parted.

A recording is a debugging aid, not a save. The format stays at 1 with no compatibility promise until the first release;
other versions are refused by name, and a build whose steps changed diverges at the first digest. A recording replays
on the machine and build that made it: the platform's `ln`, `exp`, `sin`, `cos` and `tan` differ between systems, so
another machine or build may part from it. A level change is
recorded by the level's name (`{"replace_level":{"level":"k00_marsh"}}`), and a replay builds each level it enters as
it opens (`GameReplay::into_session`), since the loop thread builds none. A recording covers the `--start` game alone
and ends when it stops.

## Files

- Game files live in `appdata/` beside the executable when writable, as X-Ray keeps its own there, else in the local
  data directory (`com.xrf.game`): `settings.ltx`, `cache/game/` (renderer pipeline cache), `screenshots/`, `captures/`
  and `crashes/` (`GameDirectories`). The editor shares that `appdata/`: the logs are both apps', and its caches are in
  `cache/editor/`, since each app prunes only its own.
- A run that ends in an error or a panic saves a crash report in `crashes/<UTC time>.<process>/`: `report.txt` (time,
  uptime, version, system, command line, the error and the first panic with its backtrace) and copies of the run's log
  and `settings.ltx`, so the crash outlives the logs' pruning. The newest 10 are kept (`GameCrashReports`). A run a
  person watches then shows an error dialog with the cause, the start of the backtrace and the report's directory; a
  bridge's child, a replay run to its end and a shader export show none (`GameCrashHandler`,
  `GameArguments::is_attended`). A panic on the main thread stops the renderer, window and platform in order, then
  goes on, so the process still exits with 101.
- Logs are `xrf-game.<UTC start>.<process>.log` in the shared `appdata/logs/`, through
  [xrf-logging](../../crates/xrf-logging/README.md) (`GameLogSetup`, `GameLog`). Console
  `log_level [target] [level|default]` shows or sets the level for all targets or a prefix, starting from `RUST_LOG`;
  it filters the file and the drawer, and is neither sent to the loop nor recorded.

## Checks

Run `cargo test --locked -p xrf-game` from the repository root, or `cargo make check-game` for every game crate's tests
and Clippy. Opening, drawing and shutting down a level are checked by running the game on a tree.
