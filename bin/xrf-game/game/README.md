# xrf-game

The native game binary, at its earliest prototype: it opens a level of an X-Ray game tree in a window and walks the
actor over it, or flies the player's camera. Its library holds how this program is put together, kept apart from
`main` so it is tested: arguments, directories, logging, the key bindings, the tree and level it opens, the view it
draws, the game's systems composed into the loop's state, and the run that ties them. What it draws with is
[xrf-game-settings](../settings/README.md)'.

## Running

```powershell
cargo make build-game
cargo make run-game --root C:\Games\anomaly --level zaton
```

`build-game` builds the game and its MCP bridge (`dev-optimized`, into `target/dev-optimized`). `run-game` runs the
game with that profile; every argument after the task's name is the game's own, the tree and the level among them, so
the task names no folder and no level of its own (`cargo make run-game --root <tree> --level zaton --mode walk --seed 7
--listen`, or `--root <tree> --replay <file>`).

- `--root <path>` names the game tree: an installation with its archives (Anomaly), a folder of volumes, or loose
  `gamedata`, mounted and its engine detected as the tools do (`GameTree`). Without `--level` the game lists the
  tree's levels and exits.
- `--level <name>` names the level by its folder under `levels` (`GameLevel`). The camera starts at the level's start:
  an arrival or the actor's eye under open sky, nearest its centre.
- `--mode fly` (the default) flies a free camera; `walk` starts on foot, the actor walking the level's collision.
- `--seed <number>` keys every random draw of the new game, so the same seed starts the same game; without it a new
  one is made from the clock and logged, so a run can be repeated.
- `--preset <name>` starts from a preset in place of the settings file's; `--set <path>=<value>`, repeated, changes
  one setting for this run, over the settings file, never written back.
- `--record <file>` records the session to that file; `--replay <file>` steps a recorded session again on the same
  tree, taking the level, seed and mode from the recording ([Recording and replaying](#recording-and-replaying)).
- `--paused` starts the game paused at its first tick, drawing on, until `pause off` or Escape lets it run or `step`
  runs it some ticks; with `--replay` a recording is stepped through from its start.
- `--mcp` turns the control endpoint on: requests on standard input, answers on standard output, as the MCP bridge
  ([xrf-game-mcp](../mcp/README.md)) starts the game. Its input ending quits the game. The endpoint is built into
  every game and started only by `--mcp` or `--listen`; without either the game reads no input and listens on no port.
- `--listen` turns the endpoint on for a game started by hand: it listens on a loopback port
  and writes how to attach, its token and its process, to `attach.json` in its own folder, removed as it exits; the
  bridge's `game_attach` reads it, and a bridge leaving quits nothing: what it asked is dropped and what its input
  held is let go. Ignored with `--mcp`.
- `--replay` beside `--level`, `--mode`, `--seed` or `--record` is refused, in the words the bridge's `game_start`
  refuses the same (`GameArguments::check_replay`, held against `GameLaunch::check` by a test).
- `--window-input on|off` (`on` unless given, for a game started by hand and one the bridge starts alike) says whether
  the window's keyboard, mouse and gamepads play from the start: `off` leaves only the control endpoint's input
  playing, so a run an agent drives holds its pose whatever reaches the focused window
  ([Window input](#window-input)). Closing and resizing the window work either way.

The cursor is grabbed for mouse look, turned at `input.sensitivity` (0.0025 rad a count). The keys are the tree's own,
its `configs\default_controls.ltx` (`GameControls`: `bind` and `bind_sec` lines, X-Ray's key names read as SDL's,
`GameKeyNames`), Call of Pripyat's where the tree has none: W, S, A and D move, Space jumps (rises in flight), Left
Ctrl sinks in flight, Left Shift walks (flies faster), X toggles sprinting, F12 takes a screenshot (`bind screenshot
kF12`, X-Ray's `kSCREENSHOT`); N switches between walking and flight, as an engine's noclip does. The player's own
bindings (`input.bindings`, `input.bindings_secondary`, set by the console's
`bind` and `bind_sec`) are laid over them (`GameBindings`), and the settings file keeps only those. The window's close
quits. Escape shuts the console's drawer, else leaves tools mode (F10), else ends a free camera's flight, else pauses
and resumes a running game; Pause/Break pauses and resumes a running game whatever holds the keyboard. Every key the
game reads by itself is named once, on `PlatformScancode`.

## Profiling

The `tracy` feature makes every scope in the game a zone of a Tracy capture, through
[xrf-profiler](../../../crates/xrf-profiler/README.md), as the CLI and the desktop app do; `tracy-memory` adds every
allocation with its call stack, for what holds memory, never for timing. Both build on the `tracy` profile (release
code with line tables, in `target/tracy`):

```powershell
cargo make build-game-tracy
cargo make run-game-tracy --root <tree> --level <level>
cargo make run-game-tracy-memory --root <tree> --level <level>
```

Each task takes the game's own arguments as `run-game` does; connect Tracy 0.14's profiler, then run. Switching
between the two features rebuilds the game in that one folder. The threads keep their own names (`xrf-game-loop`,
`xrf-game-open`, the renderer's and the pool's). The scopes are coarse, none per object:

- the loop's thread: `loop tick` (a tick's work, its sleep left out), `loop step` (its commands and systems),
  `movement`, `physics step`, `alife` with `alife switch`, `alife schedule` and `alife hooks` on an
  update's tick, `game frame` (the frame published), `loop witness` and `state digest` while recording or replaying;
- the main thread: `main iteration` with `main wait`, `main events`, `main flow`, `main console`, `main layers update`
  (the player's `main feed read` within it) and `main draw`, which holds the developer layer's `developer build`,
  `developer panels` and `developer layer build`;
- the load: `load tree`, `load level`, `load new game`, `load physics`, `load audio` and `load level source`.

A build without the feature holds none of them: the scopes compile to nothing.

## The console

Grave opens the console's drawer. A line is a command and what follows it, or a setting's dotted path alone to show it
and with a value to set it, as X-Ray's console takes them ([xrf-game-console](../console/README.md)); the bridge's
`game_console` runs the same lines. `help` lists every command; `help <command>` says how one is written and lists the
values each of its words takes (`help draw`: `kind: squads, smarts, switch, graph, volumes`, `switch: on, off`);
`help <setting>` shows its value and what it takes, a flag, a number and the bounds it is held to, or one word of a
list (`GameSettingDescription`, asked of the settings themselves); a name that is neither is refused with the nearest
names. Tab completes a command's or a setting's name, and past the name a word from the same list its `help` shows
(`draw s` offers `squads`, `smarts`, `switch`), the line taken as far as the choices agree, the choices listed under
it. Each list is declared once on its command from the list it parses the word by (`GameDrawKind::ALL`,
`GameDebugView::ALL`, `DeveloperPanelKind::ALL`, `GameScreenshotKind::ALL`, `GameConsoleSwitch::ALL`), and a test runs
every line completion offers through the console.

## Window input

Whether the window's own input plays has one owner for the run (`GameWindowInput`, `input/`, held in the layers'
context): `--window-input` sets it as play starts, the console's `window_input [on|off]` (`GameInputCommands`; alone
it shows, never switches) changes it while the game runs, and play reads it in one place, where it drops the window's
keyboard, mouse, gamepad and focus events before the layers feed theirs (`GameWindowInput::filter`). The drawer, tools
mode's General menu (Window input, checked while it plays) and the bridge's `game_console` all run that line, so an
agent that set a scene up hands the keyboard and mouse back without a restart. It is presentation's alone: a switch
sends the loop nothing, is never recorded, and works paused and during a replay. Turned off, every layer lets go of
what it holds (the player's layer sends the loop a `ReleaseAll` where the actor holds a key), as a seize makes the
layers under it do, and the
cursor is left free and takes no text, so whoever sits at the machine can leave or close the window. While it is off
the developer layer shows a notice standing in the room's top right corner, beside the frame readout and above the
panels' room (`GameWindowInput::NOTICE`), saying so and how it comes back. With it off nothing at the machine reaches
the game but the window's close and the takeover chord, Ctrl+Shift+F10 (either Control, either Shift, a repeat
aside; `GameWindowTakeover`), which the drop reads itself and keeps from every layer, so it never toggles tools mode
as F10; it runs `window_input on` as its own asker, toasted and logged, and the releases of the keys held for it are
kept from the game too. A deliberate chord, so stray input during an agent's run takes nothing over; the bridge's
played input comes in after the drop and cannot press it. While the input plays the chord is nothing of its own. The
status read tells it as `windowInput`, `on` or `off`.

## The free camera

What the view follows is presentation's, one value (`GameFollowed`) held by one owner (`GameViewpoint`, `view/`),
shared like the look: the actor's eyes, or a free camera flying apart from the actor, which stands where it was. A third
kind, an object by id whose eyes are read from its pose in the frame, is what the shape is for and is not built. The
render thread's feed (`GameViewFeed`) asks the viewpoint for each frame's camera; the readout, the bridge's status and
`pose`, and through the drawn camera the sector streaming, the sound's listener and the inspector's pick all follow it.
A-Life's switch, the actor's record, footsteps (played 3D at the actor's feet while the view is elsewhere) and A-Life's
nearest objects stay with the actor, so objects beyond its offline distance from the actor are not drawn however far
the camera flies.

`free_camera [on|off]` (no argument switches; `GameCameraCommands`) starts a flight at the actor's view as the next
frame would draw it, so nothing jumps, and ends it, the next frame drawing the actor's view afresh from the latest tick
and the look. It has no key of its own: tools mode's View menu runs the line, Escape ends the flight, and the bridge
reaches it through `game_console` or `pose` with `camera: "free"`. The View menu lists the free camera first, then
every `draw` kind from `GameDrawKind::ALL` (`draw <kind> on|off`), then the pictures `debug_view` shows
(`debug_view <view>|off`), each group under a line. While it flies the player's layer (`GamePlayerInput`) routes the
movement bindings to it (`FlyMode`'s rule, `noclip`'s speed to start), the mouse turns it with no roll, the wheel
doubles or halves its speed from 0.5 to 160 m/s, and the actor is sent nothing: no `Face`, no movement; only the keys
the actor held as the flight began are let go (`ReleaseAll`), so a flight begun standing sends and records nothing. A
flight (`GameFreeFlight`) keeps where it stood at its last change and flies a straight line from there, so the render
thread steps it to each frame's instant without writing, and it flies while the loop is paused or a replay plays. The
readout shows `Free camera · 10 m/s` over its pose and the actor's eyes under it.

`goto <id>` (`GameConsoleCamera::go_to`) asks the loop where an object is shown (`GameGotoRead`, `read/find/`: where it
stands, or where its outermost holder does, said so) and on the main thread stands the free camera 4 m off it along
the ground on the side the view stands, 2 m up, looking 1 m over its feet, starting the flight where none flies; an id
the registry holds none of, or an object on another level than the actor's, is refused. It sends the loop nothing, so it
works paused and in a replay and is never recorded. `pose <x> <y> <z> [<tx> <ty> <tz>] [free]` is the bridge's pose
as a line, through the same `GameControlPose::stand_camera` and its bounds
(`GameRequestKind::check_pose`, refused in the bridge's words): the actor's a recorded command answered at the tick
taking it, `free` the free camera's at once; with no target it faces as the view faces.

## Pausing and stepping

The loop is held still by named holds (`xrf-game-loop`), the game naming its own (`GamePauseReason::DEVELOPER`). The
console's `pause [on|off]` (no argument switches it: a game the developer holds still runs, one running or stepping is
held, `LoopPace::is_still_by`) holds and lets go the developer's; `step [ticks]` (1 unless given, 360,000 at most) runs
that many ticks at the tick rate, paused or running before, then pauses (`GameConsolePace`). During a step, a pause
(`pause`, `pause on`, Escape, the Pause key, the bar, the panel) stops it and holds where it stands, answering
`Step to tick 4300 stopped: paused at tick 4210`; `pause off` ends it and runs (`Step to tick 4300 ended: running`).
Escape (where no layer kept it, in play's fallthrough after the player's layer), the Pause key (the developer layer's,
read before the bindings as F10 is), the bar's Time menu and the weather panel's Pause and Step run those lines. While
paused nothing ticks: no A-Life, physics or game time; the view stands at the latest tick, the look
turns not, and the fed day holds at rate 0 (`GameViewFeed`). Drawing, the panels and the console carry on, and so does
sound (thunder, fades, rain, wind, particles, the level's emitters, music). The player's layer keeps the keys and the
mouse and sends the loop nothing while it is paused or stepping, and lets the actor's keys go as the pause begins
where it holds any. Every release of the actor's keys (a pause, a step, a held start, a lost focus, a seize, a flight,
the window's input off, a replay ending) reads one thing, what the actor holds as the loop took it: the latest frame's
`held` with the inputs sent and not yet taken played over it (`GamePlayerHeld`), so a release while standing sends
and records nothing and a refused command changes nothing. A lost
focus never pauses. A command sent while paused waits for the tick that takes it, the console answering at once
`Taken once the game steps again` rather than waiting for that tick (a refusal of the state's then only logged), and
the bridge's `pose` saying so in its `taken`. Neither a pause nor a step is
recorded; nothing of either is in `GameState` or a digest. The frame readout shows `Tick 4210 · paused` or
`Tick 4203 · stepping to 4210`.

## What the ticks cost

The loop times every tick it runs and publishes the figures beside its pace (`LoopFeed::get_timings`,
[xrf-game-loop](../loop/README.md)): the whole tick with its sleep left out, the step, each system `GameState` names
as a span (`GameState::SPANS`: `movement`, `physics step`, `alife`, the names of their profiler scopes), and the
frame's assembly, each with its latest time and its mean and worst over the last second of ticks; how late a tick's
work began after its due time, and how many of the second's ticks began more than a tick late. The state only hands
the spans on, so nothing timed reaches `GameState`, a recording or a digest
(`src/tests/game_recording.rs` walks to the same digests timed and untimed). One read of the feed, `GameTickTimes`
(`timing/`), makes everything shown of it: the frame readout's line under the game's own
(`Loop  0.42 ms · worst  1.30 ms · late  0.90 ms`, then `· 2 late` while any tick was late), the graphics panel's
Loop ticks table, the console's `tick_times` (that table as lines, then
`Over the last 100 ticks, 0 began more than a tick (10.0 ms) late`), and the status reading's `loop`.

## What the main thread costs

The main thread times its own work, always on and kept on that thread alone (`GameMainTimes` in the layer context,
`timing/`): each iteration's work with the wait for the platform's events left out, and its parts as the profiler
scopes bound them (`events`, `flow`, `console`, `layers update`, `draw`), a clock read at each boundary between them
(`GameMainLap`); how many times it woke a second; and each build of the developer layer, split into the game's side
(its lines, the panels filled, what the tools draw), egui's run and the tessellation into the layer
(`DeveloperLayer::get_build_times`), with how many builds a second. Each keeps its latest and its mean and worst over a
window that ends by the clock about every second (`GameMainWindow`, summed by the loop's `LoopTimingSums`), so a rate is
the window's records over its length. Nothing of it reaches the loop, the state, a recording or a digest. The same
`GameMainTimes` makes the frame readout's line under the loop's
(`Main  0.42 ms · worst  1.30 ms · build  0.90 ms ·  128 wakeups/s`), the graphics panel's Main thread table, the
console's `main_times` (that table as lines, with a `per s` column on the iteration's and the build's rows, then what
the window covers; it answers at once and while the level opens, which is why it is a command of its own beside
`tick_times`), and the status reading's `main` (`spans` and `builds` each with `lastUs`, `meanUs` and `worstUs`,
`wakeupsPerS`, `buildsPerS`; every span listed and every figure `null` before it is known).

## Drawing in the view

What the developer's tools draw into the view goes through one sender, `GameDrawing` (`draw/`), from each build of
the developer layer, through `GameDrawView` (the renderer's `Selection`, `Overlays` and the view's helper options),
each sent only as it changes; nothing reaches the loop or a recording. The inspector outlines the object it shows by
its slot (`RenderSelectionTarget::Spawn`) from the moment it is asked until a read finds it gone or the panel shuts;
an object nothing draws (offline, held, no look) is marked instead by an amber disc and a 2 m tick where its read
placed it. While the view follows anything but the actor, a cyan post 30 m tall and a ring 2 m across stand at the
actor's feet. The console's `draw [kind] [on|off]` and the bar's View menu switch the kinds, all off at start, held
in `GamePanels` and never saved: `squads` (a point at each squad on the shown level, magenta with a member online,
dim purple without, a line to its smart terrain fading to blue), `smarts` (a blue 15 m post at each smart terrain),
`switch` (green and red rings at the online and offline distances round the actor's record, a point at each object
switching by them, green online, grey offline), `graph` (the game graph's vertices and edges on the level, pale grey,
depth-tested) and `volumes` (the level's smart terrain, restrictor, anomaly and level changer helpers, which the view
otherwise hides). One `GameDrawRead` snapshot four times a second while a kind is drawn feeds them; `frame_times`
adds `Drawing: squads, switch` and the status read names them (`drawn`). No labels: the renderer draws no text in the
world.

The console's `debug_view [view|off]` and the View menu's last group show one of the renderer's debug views in place
of the normal picture (`GameDebugView`, its list `ALL`, the menu offering the normal picture, the AI map's missing
links, high and low cover, albedo, normals, light, cascades and overdraw; the rest by the console; FSR's own targets
left out). It is presentation's, held in `GamePanels` and never saved, sent as the view's `mode.debug_view` with its
settings; the AI map's views read the map the level already uploaded as it opened, so nothing is read again. While one
shows, the readout says `Debug view: AI map: missing links`, `frame_times` adds `Debug view: ai_links` and the status
read names it (`debugView`, `off` for the normal picture).

## Screenshots

The console's `screenshot [clean|tools]` (`GameScreenshotCommands`, X-Ray's name), the screenshot key (the
`screenshot` action, F12 from the tree's `bind screenshot kF12`, rebound by `input.bindings.screenshot`), the bar's
General menu (Screenshot, Screenshot with tools) and the bridge's `capture` take one. `clean`, the bare command's, is
the world alone: the renderer's own `RenderCommand::Screenshot` draws the view's finished frame again whole, with no
overlay (the `draw` kinds, the actor's marker), no outline of the inspected object, no helper (the volumes) and no
layer (the readouts, panels, bar, toast and notice); a debug view shows, as it is the picture itself. `tools` is the
frame the window presents (`RenderCommand::Capture`). The key takes a `tools` shot while tools mode is on, a `clean`
one otherwise, and nothing while the drawer is open; the developer layer reads it before any other key, so it works
paused, from a free camera and in a replay. While the level opens the console answers that no game runs.

The line asks play (`GameConsoleEffect::Screenshot`), which reads what the shot shows on the main thread
(`GameScreenshotMetadata`, rendered from where the game stands, `GamePresentationStatus`, with the latest frame's
tick, day and elapsed time, and no file path), asks the renderer for the frame and hands both to
`GameScreenshotWriter`, one named thread (`xrf-screenshots`) that waits for the frame (10 s from the ask), encodes the
PNG and writes it, so neither the console nor the bridge holds the main thread; at most eight shots wait in it, the
next refused with its reason. The file,
`ss_<date>_<time>_(<level>).png` in local time under `appdata/xrf-game/screenshots/` (the bridge's are
`capture_...` under `captures/`), is staged in a hidden sibling and linked under the first name no file holds, `-2`
and on for a second shot in the same second, so nothing is replaced and no part-written file stands under a name. The
PNG carries the metadata as JSON in one `iTXt` chunk under the keyword `xrf-game`, by the readings' rules, and is
tagged sRGB. It is lossless either way: a player's screenshot, kept, at the `png` crate's balanced level (13.7 MB of a
4K frame of Zaton in 1.7 s), a capture, read once by an agent waiting on it, at its fast level (17.3 MB in 44 ms;
`GameScreenshotPlace::get_compression`). The line answers once the file is written, and a key's line is toasted
even when it succeeds; the writer logs each under `xrf_game::screenshot`. A shot sends the loop nothing and is never
recorded.

## The run

What the game holds lives as long as one of three things. The host, for the whole run: the shell (`GameShell`: the
window and the renderer) and `GameHost` (the tree, its configs read once and kept, its game materials, the audio
server). The game, what a save holds: `GameProgress` (the seed, the game's own time `GameTime`, the object registry,
A-Life, the player's object), the player's movement, and the hook registry its systems act through
(`xrf-game-hooks`, every point registered with its system's own behaviour at the game's start, which a script will
override by name). The level, built again for each: `GameLevelState` (the physics
world, the game graph's level) and what the world shows of it. `GameCommand::ReplaceLevel` hands the loop a level built
beside it in whole; the game goes on over it, the player stood at the level's start and its record teleported to the
level entered (`GameState::teleport_player`).

The arguments build a `GameLoadRequest` (the tree, the level, a new game and its seed, how the player moves), and the
load runs on a thread of its own (`GameOpening`) while the main thread starts the shell and draws the loading view:
the flow (`GameFlow`) is Loading from the launch, the game starts under the view once opened, and is Playing once the
level is streamed. `GameSession` opens what the load asks on the mounted tree: the level, the sound (`GameSound`:
Steam Audio from `.sdks` or beside the executable, dry without it), what the world shows, and a new game's
`GameState`: every object of the tree's `all.spawn` in the object registry (`xrf-game-objects`), the spawn's actor as
the player's object, the player's movement at the level's start, the player's record teleported there on the graph
level opened whatever level the spawn stood it on (`GameState::teleport_player`, before the loop's first frame, with no
game or level vertex, as the start names none; on no level where the game graph holds none of that name, where
A-Life's switch rests), and A-Life (`xrf-game-alife`) by the tree's
`[alife]`, which switches the level's objects online around the player's feet; the game's day runs by `[alife]`'s
`start_time` and `time_factor` (`GameClock`). The spawn is read once for its objects, its game graph and its patrols
(`GameTree::read_spawn`, `GameSpawn`); every config the game reads (`[alife]`, `[actor]`, `[hud_sound]`, the controls,
the simulation's) comes through `GameConfigs`, the tree's `configs` in its dialect (a DLTX mod's overrides applied)
with `system.ltx` resolved, read by `xrf-game-config`, and what does not read is logged as issues naming its file,
section and key. The simulation's
start squads are then created with their members (`xrf-game-simulation`'s `SimulationStart`), every draw keyed by the
game's seed: `--seed` names one, or a new one is made from the clock and logged, so a run can be repeated. That new
game (`GameStart`) is read beside the level on the session's pool, and so is the level's physics world
(`xrf-physics`): its `level.cform` as one mesh, the faces of passable game materials (`gamemtl.xr`) left out, which
takes the longest: Anomaly's `zaton` opens in about 1.9 s, 157,722 of its 2.5 million faces passable, with 393 squads
of 937 members across its levels (seed 7).
`GameRun` starts the load, then the shell: the window through `xrf-game-platform`, the view (`GameView`: the render
queue with the game's pipeline cache, its world, the viewport filling the window), and once opened the game loop
stepping the session's state.

What the loop publishes (`GameFrame`) is the player's camera with the count of times it was stood somewhere (the
registry's count of the player's teleports: movement writes the player's place each step as a move, or as a
teleport where the camera was posed somewhere since, and the game teleports it at a new game's start and a level
entered), what the actor holds as the loop took it, its feet, the game's
day and every online object's pose, in id order, each with its own count of teleports (`GamePose::teleports`); a
frame is never digested. `GameState::release` releases an object and hands what the registry let go to every table
the state keeps by id, naming each of its fields so a table added does not build until it forgets released objects.
What happens once is an event (`GameEvent`: the player's steps, played in order by
`GameFootsteps`, and the objects A-Life switches, kept by the running game in a bounded history: `GameAlifeHistory`,
`read/events/`, the last 5,000 with the tick that told each and how many it let go since the game began, kept on the
main thread, never digested or recorded, and read by the A-Life panel's Events, the bridge's `events` read and
`alife_events [count]`), queued in order; what a tool asks is read
from the state between ticks (the control endpoint's reads, the console's). The look is presentation's (plan
decision 26, `GameLook`): the mouse turns it on the main thread at once, the world's view reads it at each render
frame's start (`GameViewFeed`), and the loop is sent the heading whole once a frame it changed
(`MovementCommand::Face`). A look reaches the view in 5.7 ms at the median, 11 at p90, against 12 and 19 when the loop
turned the view a tick at a time (Zaton, 2026-11-27). The view's position, like the day, is drawn a tick behind,
between the two latest ticks by where the frame's instant falls between theirs, so a step up, a landing or a wall met
in one tick is drawn as it happened, never carried past where the actor stands (`GameViewpoint::get_actor_camera`). A
late tick holds the view at the latest (a stall, nothing guessed past it); a camera stood somewhere between the two
ticks, which the frames tell by their teleport counts differing, is drawn there at once, so a pose never sweeps the
view across the level.

The weather is presentation's, neither stepped nor recorded nor saved (`weather/`): the load reads the level's
environment with the level (`GameLevel`, `LevelEnvironmentPart`), the running game keeps its names
(`GameWeatherNames`: the cycles the level offers, every cycle and effect) and what it last asked (`GameWeather`), and
plays the level's first offered cycle as the level is shown, which the fed day then runs. The view plays a cycle or an
effect under one short lock of the world and keeps the world's latest weather report from its sink
(`GameWeatherView`); the console's `weather`, `weather_list`, `set_weather` and `set_weather_fx` act through it. The
level's music is presentation's too, the world's schedule: `music`, `music_list` and `set_music <track>|auto` read and
steer it through the view (`GameSoundView`, `World::command_music`) under one short lock, taken during a replay and
never recorded.

The main thread plays through a chain of presentation layers (`GameLayers`, each a `GameLayer`), topmost first, over
what they share (`GameLayerContext`: the window, the view, the settings, the console, the flow), which play owns and
lends each layer in turn, so no layer holds another:

- `GameControl`, with `--mcp` or `--listen`: the control endpoint. Each frame it settles in one order, stated on the
  type: the level's `ready` once, input requests whose input ran out, waiting requests whose answer came or deadline
  passed, then every endpoint message in order (a request checked by the wire's `GameRequestKind::check` and done or
  kept; a bridge leaving; the starting bridge's input ending, which quits), then waiting requests again.
  `GameControlInput` plays the input an agent sends to every layer as the window's own and answers a request once its
  last step, a trailing wait included, has run out (`GameInputSteps` lays the steps out in time over the lengths the
  wire counts, as [xrf-game-mcp](../mcp/README.md) describes each). It knows what its
  delivered input holds down, so a bridge leaving lets every key and button go, drops the input not yet delivered, the
  requests not yet answered and their console lines' answers, and the next bridge starts from nothing held. `pose`
  (`GameControlPose`: the actor's, a camera command to the loop, a walking actor moved with it, refused while a replay
  lets live commands go; or with `camera: "free"` the free camera's, taken at once, paused or replaying), `console`,
  `wait`, `capture` (a [screenshot](#screenshots) of `mode` `tools`, the presented frame, unless `clean` is asked,
  filed in `appdata/xrf-game/captures/`, answered once the writer wrote it: `path`, `widthPx`, `heightPx`,
  `sizeBytes`, `metadata`) and `quit`. A `wait` (`GameWait`) waits
  for a tick, ticks or game seconds from the latest frame, or a log record holding a text, logged after it was taken
  (a `LogWatch` armed on the logger's `LogWatches`, leaving out the console lines' own echo), within its own timeout;
  it fails at once where the loop is paused short of a tick or time goal (the simulation state read before the frame,
  as it is published after it), or stopped; a goal met before its `console` line answered is held until it does. A
  console line, a read of the loop or a capture waits at most 35 s, past the bridge's 30 s, then fails by its reason.
  A `read`
  (`GameControlRead`) answers as JSON what a developer panel shows, through the panel's own read from what a build
  lends the panels (`GamePanelLent`, which lends only what panels read): the status, A-Life, an object and a find
  (`GameFindRead`, `read/find/`, the console's `find <text> [count]` too: the objects on any level, online or not,
  whose name, section, class or story id holds the text, ignoring ASCII case, or whose id it is; those on the actor's
  level nearest it first, then the rest in id order, bounded with `moreMatched`) through the loop's `GameRead`s,
  A-Life's events from the running game's history at once (`GameAlifeEventsReading`: those after `after_tick`, the
  newest `rows` first, each `tick`, `objectId`, `kind` and the kind's own fields, with `dropped`, `oldestTick`,
  `newestTick` and `moreMatched`), the frame from the view's latest report and frame times, the weather through
  `GameWeatherShown`, the sound through a `GameSoundRead` of its own, made at most four times a second. The status's
  presentation half is one `GameStatusShown`, assembled for a status read alone: where the game stands
  (`GamePresentationStatus`, below) and what the readout measures (memory with the commit and the private working set,
  the loop's tick times as `loop` and the main thread's as `main`, in microseconds). From the presentation status it
  names what the view follows, window input, what is drawn, the debug view, `isReplaying`, and `simState` (`kind`
  `running`, `paused` or `stepping`, `pauseReasons` by name, `untilTick` while stepping), `seed`, `weatherCycle`,
  `gameElapsedMs`, `tools` (`isOn`, `panels`, `inspectedId`, `isDrawerOpen`), `recording` (`recordPath`,
  `replayPath`) and `movement` (`GameMovementReading`, from the feed's last two frames: `mode`, `isNoclip`, a walking
  actor's `stance`, `gait` and `isOnGround`, `speedMPerS` the feet's distance between the two over the ticks between
  them, `held`; the frame carries the mode, stance, gait and the physics world's ground for it, and is never
  digested); the loop's own read gives its tick, time of day, the actor's camera and A-Life, so its `tick` may stand a
  tick ahead of the latest frame's `gameElapsedMs`. What is unanswered as play ends is answered as failed. A failure is
  answered as its reason alone, which the bridge says the game refused.
- **What a reading says** (every `...Reading` view, and the answers of `pose`, `wait` and `capture`), one rule held by
  tests: every field is always present, nothing is omitted; a value not known is `null`; a list is always a list,
  empty where there is nothing; why something is absent is a string field beside it named for it with `Absent`
  (`listsAbsent`, `reportAbsent`, `audioAbsent`, `frameTimesAbsent`, `gpuTimeAbsent`, `graphAbsent`), `null` where it
  is not absent; a frame read names the `sections` it answered, a section not asked null with no reason. Every number
  the game's own views write names its unit (`positionM`, `headingDeg`, `untilUpdateMs`, `worstUs`, `committedBytes`,
  `widthPx`, `speedMPerS`) or is plainly a count, an id, a tick or ticks, or a ratio (`timeFactor`). The renderer's
  and the world's reports a reading carries keep their own names (a frame's `phases` and `passes` milliseconds, its
  `memory` bytes, the weather report's `time` seconds, the sound report's `gameTime` milliseconds).
  <!-- todo: name the units of the renderer's and the world's report fields an agent reads, as the game's views do -->

- **Where the game stands** (`read/presentation_status/`): one `GamePresentationStatus`, built on the main thread
  from the layer context in one place (`GamePresentationStatus::read`), holds presentation's side of it: the running
  game's level, seed, simulation state (the loop's `LoopPace` as its feed last published it), weather cycle, latest
  frame, and the file recorded to or replayed with whether the replay still plays (`GamePresentationStatusGame`, none
  while no game runs); what the view follows, the camera it is drawn through, what is drawn and the debug view
  (`GamePresentationStatusView`); tools mode, the open panels, the object the open inspector shows and whether the
  drawer is open (`GamePresentationStatusTools`, the drawer mirrored into `GamePanels` by the developer layer as it
  turns); and whether the window's input plays. Three renderers read it and nothing else of these facts, so where two
  name one they name it from the same field: the status read, a capture's metadata, and the developer layer's
  readout, which builds it once a build and lends its simulation state to the bar and the panels. It sends the loop
  nothing and is never recorded.
- `GameDeveloper`: tools mode's bar, the console's drawer, the log's records in it, the frame and camera readouts, the
  developer panels held open, a toast of a tools' line answered while the drawer is shut, and the load's view. Tools
  mode is on and off by the console's `tools [on|off]`, which F10 and Escape run too, kept with the open set
  (`GamePanels::is_tools`); while it is on or the drawer is open the layer has the keyboard and the mouse, the player's
  layer released once, and a line switching it with no event is followed by the chain's `settle_input`. The console's
  `panel` lists the panels, `panel <name>` opens or shuts one and
  `panel <name> on|off` sets it; the open set (`GamePanels`) lives in the context, lent to each console line, and is
  forgotten at exit. Each panel has its own source (`GamePanelSource`, registered once in `GamePanelSources`), which
  owns its view, fills it only while open from what the build lends (`GamePanelLent`), lets go of its reads while shut,
  and hands over what the panel asked (`GamePanelAsk`). `graphics` (`GameGraphicsPanel`): the
  recent frame times, the loop's tick times (`GameTickTimes`' table), the main thread's (`GameMainTimes`' table), the
  frame report's phases, passes, sizes, counts, memory (the process's commit and working set first) and render graph,
  and the render, view
  and upscaling settings, an edit or its switch for timing passes on the GPU run as the console line that sets it,
  answered in the drawer. `alife` (`GameAlifePanel`): where A-Life stands, its last update with the tick it ran at,
  and the 50 online objects and squads nearest the player, read from the loop four times a second at most, one read
  in flight (`GamePanelRead`), with how long ago the shown answer came, and, shut at first, the 50 newest events of
  A-Life's history, made again only once something new was told; a row of any list clicked inspects its object.
  `weather` (`GameWeatherPanel`): the day and
  the weather as the latest frame, the weather presentation asked and the view's report stand, the report's mix, and
  controls for the offered cycle (cut or fading), the effect, the pause and steps of 1, 10 and 100 ticks, the time of
  day and the time factor, each run as the console line that sets it; the time's drawn disabled while no game runs or
  a replay plays, which says why, and the pace's while no game runs.
  `inspector` (`GameInspectorPanel`): one object as the registry holds it (`GameInspectRead`, `read/inspect/`: its
  record, relations, schedule and concern tables), read again four times a second while open; the console's
  `inspect <id>` shows one there, opening the panel (`GamePanels::inspect`), and so does a row clicked in the A-Life
  panel, run as that line; while it is open a left click on the view in tools mode or through the open drawer is
  picked (`GamePickView`, `RenderCommand::Pick`), a drawn object's slot read to the id standing in it and inspected
  through the same line, the level or nothing said so. `audio` (`GameAudioPanel`): what the level shown plays and how
  it is heard, read in place at most four times a second while open (`GameSoundRead`): the world's report under one
  short lock (`GameSoundView`, `World::report_sound`) joined by `LevelSoundReport::join` with the running game's audio
  server's description of its scene (`GameSoundServer::describe_scene`, answered by the audio's control thread within
  the tick it is in, never the device), each under 0.2 ms on Zaton; the volumes from the settings, each let go of run
  as `audio.volumes.<name> <value>`; the listener, the voices loudest first, the music with the level's tracks to pick
  (run as `set_music <track>|auto`) and the ambient's channels, the mixer with its refusals and the gains the audio says
  it plays at, and the acoustics. Tools mode's bar (`GameBar`), its menus made each fill while tools mode is on and
  handed over only where they differ: General (Save settings, Window input, checked while it plays, Screenshot,
  Screenshot with tools, Quit), Panels
  (every panel, the open ones checked), Time (Pause, checked while the developer's pause holds the game still, and Step
  1, 10 and 100) and View (Free camera, checked while it flies, every `draw` kind, every offered debug view); each item
  clicked runs its console line (`save`, `window_input on|off`, `screenshot`, `screenshot tools`, `quit`,
  `panel <name> on|off`, `pause on|off`,
  `step <ticks>`, `free_camera on|off`, `draw <kind> on|off`, `debug_view <view>|off`) as the tools' own
  (`GameConsoleAsker::Tools`), echoed in the drawer and toasted while it is shut, as every panel's line is. Each line
  anything but the drawer runs is built by its command's own module (`create_*_line`, or a constant for a fixed line),
  and one test runs every built line through the console. Every console line run is logged at debug under
  `xrf_game::console::line` with who ran it (the drawer, the tools, a key, the screenshot key, the bridge), not its
  answer. The screenshot key is read here, before any other key, by the player's binding, while the drawer is shut.
- `GamePlayerLayer`: the game itself, what it makes of input in `GamePlayerInput`. The mouse turns the look, the keys
  bound become the loop's movement commands (the player held while loading, and sent nothing while the loop is paused
  or stepping), or while a free camera flies they fly it; each frame the loop is checked for still stepping and what
  its steps told is played.
  A refused command of the player's (`GameLayerContext::send_player`) is let go unsaid and changes nothing of what the
  actor holds: a replay refuses them all while the look follows it, and a stopped loop ends play at the layer's next
  check.

Every sender of a command, the console, the bridge's `pose` and the player, goes through the loop's `GameLoop::send`
(`GameRunning::send`) or `send_answered`, which answer why a command is not taken (`LoopRefusal`); none checks the
replay itself. The state answers what it made of a command at the tick that takes it (`GameRefusal`, by system: the
time refuses a factor that is no number above 0), heard only by the console's `send_answered`.

A frame of `GamePlay` waits for the platform's events until a layer's next work is due (`GameLayer::get_due`) or
another thread wakes it through the platform's waker (`PlatformWaker`): the loop as it publishes each frame and as it
stops, the load's thread with each thing it opened, the endpoint's reader with each request, the renderer as the level
first stands ready. So the main thread runs about 130 times a second while a game plays and 30 otherwise, and a request
is taken within 0.1 ms of arriving. It then offers each event down the chain until a layer keeps it
(`GameInputFate`); moves the flow and then every layer on, from the top; and has them draw, from the bottom. A layer
that seizes the keyboard and the mouse, as the console does opening, makes the layers under it let go of what they
hold and frees the cursor (`GameCursor`) until it yields them (a free camera's keys, while one flies); while the
window's input plays nothing the cursor is free and nobody's. What no layer keeps is the window's own: its close, its
resize, and Escape, which pauses and resumes a running game. A new layer, a HUD or a menu, is its type and a `push`
where `GameRun` builds the chain.

The context owns the settings store (`xrf-game-settings`' `GameSettingsStore`) outright and lends it to the console
(`GameConsole`) a line at a time, with the running game's loop, whichever layer enters the line, the drawer or the
bridge. A command that changes the game sends the loop a `GameCommand` and answers once the tick that takes it did:
its own `done` wording, or `Not taken: <reason>` where the state refused it, as it says the loop's own refusals at
once (a replay letting live commands go, a stopped loop); while paused it answers at once that the command waits for
the game to step. One that shows it (`status`, `alife_status`, `hooks`: every hook point in name order with its kind
and whether it holds its default) asks the loop for a `GameRead` (`read/`, shared with
the developer panels; `GameRead::ask` wraps the loop's snapshot in a `Pending`), run between two ticks against the
shared state and described on the main thread. The context keeps each line until it is answered
(`GameConsoleFlights`): the drawer shows lines in the order entered, each echoed with its answer, and an agent is
handed its own answer as it comes. A line whose answer has not come in 20 s (`GameConsoleFlights::ANSWER_DEADLINE`,
short of the bridge's 30 s) is answered `No answer came in 20 s: the game did not answer the line`, so a hung loop
never hides the lines after it. `GamePlay` applies what
changed once a frame, by group: the view's groups to the renderer, the input group to the running game, which owns
its keys (its tree's controls with the player's bindings over them) and binds them again, and the audio group's volumes
to the running game's mixer (`GameRunning::set_volumes`), which a game also takes as it starts, so a volume set while
none runs plays from its first sound; the run saves what changed as it quits.

The game's one-off sounds, the player's footsteps, reach the level's sound over a channel opened as the level is
shown (`xrf-world`'s `WorldSoundCues`): the main thread reads a sound's file the first time it is played and queues
the cue, and the world starts it at its next frame, so playing one never takes the world's lock, which the render
thread holds while it runs the world for a frame (about 65 µs a frame on Zaton, 0.3 ms at most).

A loop that faulted or stopped ends the run with its reason. On quit it stops the loop, detaches and stops the view,
then drops the window.

## Recording and replaying

A session is reproduced from what it started with and the commands its ticks took. `--record <file>` writes them as
the loop steps (`GameRecorder`, a witness of the loop): one JSON value a line (`GameRecordingLine`), the header first
(`GameRecordingHeader`: the format's version, the level, the seed, the mode, the tick rate), then each command with the
tick that took it (`GameRecordedCommand`), a digest of the state every hundred ticks, and the tick the session stopped
at. Lines reach the disk with each digest, and a recording cut short by a crash ends at its last line.

`GameStateDigest` stands for the state between two ticks: the seed and time, every table of the object registry, what
A-Life keeps between updates, the level's place on the game graph and the player's movement, fed with the tick to
`xrf-game-objects`' `StateHasher` (FNV-1a over their values' bytes, nothing formatted) through `StateDigest`. Every
type of the state implements it by naming each of its fields, so a field added anywhere does not build until it is
digested or left out with why: the physics world is covered through the player it moves (a walking actor by the
engine's number alone, so the same walk in two worlds digests the same), the hook registry holds functions, not data,
and A-Life's settings, data and last update's reports are not what its steps keep. A test
(`src/tests/game_state_digest.rs`) pins the digest of a fixed flight over the tests' game together with the format's
version, so a change that moves digests fails until the version goes up.

`--replay <file>` opens what the header says on the tree `--root` names (`GameReplay`), steps the recorded commands at
their ticks with live input let go and the view facing where the session faced, and compares the state with each
recorded digest (`GameReplayCheck`). The log says how it went: `The replay followed its recording to its end at tick
N: all M state digests matched`, or an error naming the tick of the first digest that differed. From the recording's
end the game takes input again, so a replay can be played on from. With `--paused` it starts held at its first tick
and is stepped through with `step`; pauses and steps are never recorded, and a command sent during a pause is recorded
at the tick that took it.

A recording is a debugging aid, not a save: one of another format version is refused, and a build whose steps changed
parts from an older recording at the first digest. The format is 6: a new game's start teleports the player's record to
the level played, which moves the level index and the player's teleports, so format 5 is refused by name, as
formats 1 to 4 are (format 5 hashed the state's values rather than their `Debug` text; format 4 had the object
registry count each object's teleports, where format 3 had movement count its camera's). A
level change is not recorded yet; a recording ends at one.

## Files

- Its own files sit under `appdata/xrf-game/` beside the executable when that directory accepts files, else in its
  local data directory (`com.xrf.game`): `settings.ltx`, `cache/` with the renderer's pipeline cache, `screenshots/`
  with the player's screenshots and `captures/` with the bridge's (`GameDirectories`).
- Its logs are `xrf-game.<UTC start>.<process>.log` in the `appdata/logs/` it shares with the desktop app, through
  [xrf-logging](../../../crates/xrf-logging/README.md) (`GameLogSetup`, answering a `GameLog`: the console's tail, the
  logger's levels and the watches the bridge's waits arm). The console's `log_level [target] [level|default]` shows
  and sets the level while the game runs, for every target or a target prefix, from `RUST_LOG`'s start; it decides
  what reaches the file and the drawer, apart from the drawer's own filter, and is neither sent to the loop nor
  recorded.

## Checks

Run `cargo test --locked -p xrf-game` from the repository root, or `cargo make check-game` for every game crate's tests
and Clippy. Opening a level, drawing it and shutting down are checked by running the
game on a tree.
