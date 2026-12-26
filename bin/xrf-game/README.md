# xrf-game

The native game, an early prototype. It starts a new game from a spawn of an X-Ray game tree, as X-Ray's `start`
command does, shows the actor's level in a window, and lets you walk the actor or fly a free camera.

| Concern                                                                         | Crate                                                           |
| ------------------------------------------------------------------------------- | --------------------------------------------------------------- |
| The simulation, built with no window                                            | [xrf-game-state](crates/xrf-game-state/README.md)               |
| Opening, running and stopping games; reads of the running game                  | [xrf-game-server](crates/xrf-game-server/README.md)             |
| The play cycle: console, input, screens, loading, sound, weather, visuals, view | [xrf-game-presentation](crates/xrf-game-presentation/README.md) |
| Settings                                                                        | [xrf-game-settings](crates/xrf-game-settings/README.md)         |
| Developer tools                                                                 | [xrf-game-tools](crates/xrf-game-tools/README.md)               |

This crate's library holds the rest: arguments and launch plan, the description, directories, crash reports, logging,
the runs' assembly and the process around them. `main` only checks the processor and calls it, so all of it is testable.

## Quick start

```powershell
cargo make build-game
cargo make run-game start all --root C:\Games\stalker
```

`build-game` builds the game and its MCP bridge with the `dev-optimized` profile into `target/dev-optimized`.
`run-game` runs that build and passes every argument after the task name to the game.

## Command line

The game takes a verb and its own arguments, as `xrf-cli` does. With no verb it opens on its [menu](#the-menu).

| Command                                      | Runs                                                                                                                          |
| -------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `xrf-game [window options]`                  | The menu, with no game running. `--mode walk\|fly` sets how every game it later starts moves.                                 |
| `xrf-game start <spawn> [seed] [difficulty]` | A new game from `spawns\<spawn>.spawn` (a name, not a path), as the console's `start` does. Difficulty defaults to stalker.   |
| `xrf-game load <file>`                       | A game opened from a save file at once, on the save's spawn with its seed and difficulty.                                     |
| `xrf-game replay <file>`                     | A recording replayed in the window, taking its spawn, seed and mode from the file, then played on.                            |
| `xrf-game verify <file>`                     | A recording replayed fast-forwarded to its end with no window, renderer, audio, settings or endpoint; exits with its verdict. |
| `xrf-game console [file\|-]`                 | Console lines from a file or standard input against games with no window; answers on standard output. See below.              |
| `xrf-game validate-configs [--json]`         | The tree's configs checked with no game or window; prints each issue with its file and line. See below.                       |
| `xrf-game export-shaders [directory]`        | The built-in shaders written as `.wgsl` files (default: `gamedata\shaders\xrf` under the tree), then exits.                   |
| `xrf-game export-definition-docs <dir>`      | How to write each kind of [definition file](#definition-files): a page and a commented template, written to `<dir>`.          |
| `xrf-game help [--json]`                     | This help, or with `--json` the game's description.                                                                           |

Options go after the verb. `--root <path>` names the game tree for every verb that reads one: an installation with
archives, a directory of volumes, or loose `gamedata`; it defaults to the directory holding `xrf-game.exe`.

| Option                   | Verbs                     | Effect                                                                                                                                          |
| ------------------------ | ------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| `--mode walk\|fly`       | menu, `start`, `load`     | Walks on the level collision (default) or flies a free camera. Development runs only.                                                           |
| `--record <file>`        | `start`, `load`           | Records the started or loaded game. See [Recording and replay](#recording-and-replay).                                                          |
| `--record <file>`        | `replay`, `verify`        | Records the replay again with this build's digests, into a new file.                                                                            |
| `--save-every <ticks>`   | `replay`, `verify`        | Saves the replay's state in memory every so many ticks and loads it back in place. See [Recording and replay](#recording-and-replay).           |
| `--fast-forward`         | `replay`                  | Runs the replayed ticks back to back, without sounds or shot flashes, then continues at normal speed.                                           |
| `--exit-at-end`          | `replay`                  | Exits when the replay ends: code 0 if it matched or was recorded again, 2 if it diverged.                                                       |
| `--paused`               | `start`, `load`, `replay` | Starts paused; a new game first ticks once, so its objects come online. `pause off`, the Pause key or `step` runs it. Development runs only.    |
| `--preset <name>`        | window                    | Starts from a settings preset.                                                                                                                  |
| `--set <path>=<value>`   | window                    | Overrides one setting for this run without saving it. Repeatable.                                                                               |
| `--mcp`                  | window                    | Runs the control endpoint on standard input and output. The [xrf-game-mcp](../xrf-game-mcp/README.md) bridge starts the game this way.          |
| `--listen`               | window                    | Runs the endpoint on a loopback port for a game started by hand, and writes `attach.json` for the bridge's `game_attach`. Ignored with `--mcp`. |
| `--window-input on\|off` | window                    | Whether keyboard, mouse and gamepads in the window play (default `on`). See [Window input](#window-input).                                      |
| `--draw-hidden`          | window                    | Draws the window's frames while it is covered or minimised, so loads settle and captures answer.                                                |
| `--offscreen`            | window                    | Draws without a window or a display. See [No window](#no-window).                                                                               |
| `--development`          | window                    | Runs as a development run: development commands and options are taken. The default in `dev` and `dev-optimized` builds.                         |
| `--no-development`       | window                    | Runs as a release run, refusing development commands and options. The default in a release build. The last of the two wins.                     |

The window options go with the menu, `start`, `load` and `replay`. The other verbs open no window and take none of them,
except that `console` takes `--development` and `--no-development`. Without `--mcp` or `--listen`, the game reads no
endpoint input and opens no port.

A release run refuses development features:

- a development option exits with the usage (code 64);
- a development console command, from a line, a key or the bridge, answers `'<command>' is a development command`;
- `help` lists every command and marks the development ones `(development)`.

`xrf-game help --json` prints the game's description before anything else starts: each verb with its arguments and
options, and each console command with its arguments and answer as JSON Schema. Documentation and tools are generated
from it (`GameDescription` in [xrf-game-wire](../../crates/xrf-game-wire/README.md)).

### Command line validation

The game alone validates its command line and reads it into one launch plan (`GameLaunchPlan`). Each verb takes only
the options its run uses. These are refused like an unknown option:

- an option beside a verb that does not take it (`--seed` with `load`, `--preset` with `verify`);
- a menu option placed before a verb;
- an unknown verb;
- `--record` naming the replayed file;
- `--save-every 0`, or `--save-every` beside `--record`, since re-recorded digests may move and the loads would prove
  nothing;
- `start` naming a spawn missing from the tree's `spawns` directory.

A refused command line prints its reason and the usage on standard error and exits with code 64 (`EX_USAGE`,
`GameLaunch::USAGE_EXIT_CODE` in the wire) before the run starts. `--help`, `--version` and `help` print and exit 0.

An unattended run (`--mcp`, `--exit-at-end` or `verify`) whose game fails to start exits with code 1 instead of
waiting at the menu.

### Console without a window

`xrf-game console [file|-] --root <path> [--saves <dir>] [--development|--no-development]` runs server console
commands with no window, renderer, audio, settings or endpoint. It runs one line at a time, each after the game has
settled, for example `start all`, `pause on`, `step 1`, `travel jupiter`, `status`.

- Standard output carries only each line after `> ` and its answer. The log goes to standard error and the log file.
- It exits 0 at `quit` or at the end of input, after stopping the game.
- It exits 1 at the first failing line: a failed answer, a game that does not open, a failed level change, or a load
  not settled within 120 s.
- Window-only commands (`weather set`, `camera`, `screenshot`, `menu`) answer that they need a window.
- With `--saves <dir>`, `save`, `saves`, `saves delete` and `load` use the saves in that directory; saves made here
  have no thumbnail. Without it they answer that the run keeps no saves.

### Checking configs

`xrf-game validate-configs --root <path> [--json]` reads the tree's configs with the readers a new game uses, and
lists everything they object to in one run. It checks that `system.ltx` resolves, then the hands' motions
and the actor's accuracy (`weapons`), that every item section has a definition, and last the definition files.

```text
configs\creatures\actor.ltx:41: failure: [actor] disp_base: 'steady' is no number
definitions\items\consumables.ltx:12: warning: [effect.medkit] durration: nothing reads it; did you mean 'duration'?
configs: passed, 0 failures, 0 warnings, 43.7ms
weapons: failed, 1 failures, 0 warnings, 14.0ms
items: passed, 0 failures, 0 warnings, 2.4ms
definitions: passed, 0 failures, 1 warnings, 0.3ms
```

- The file and line are where the value is written: the parent's line for an inherited value, the section's header for
  a missing key.
- Configs that do not parse or resolve stop their checks at the first such error, since nothing after it can be read.
  The definition files are checked all the same.
- A failure is a value the game cannot read or use. A warning is a value that reads and that the game does nothing or
  less with; it never fails a check.
- `--json` prints the same as an [xrf-report](../../crates/xrf-report/README.md) `Report`. Standard output carries only
  the report; the log goes to standard error and the log file.
- It exits 0 when no check fails, 3 when one does, and 1 when the tree cannot be checked, such as one with no
  `system.ltx`.

A game started on configs that fail still starts: it logs the failures and plays on with defaults. One whose definition
files fail does not start, and its error lists every failure.

### Definition files

Definition files are every `.ltx` under the tree's `definitions` directory, written as
[xrf-game-definition](crates/xrf-game-definition/README.md) describes. The game takes from them, and from nowhere else:

- `effect`: what is put on a creature ([xrf-game-effects](crates/xrf-game-effects/README.md));
- `item`: everything of an inventory item but how it fires or protects
  ([xrf-game-inventory](crates/xrf-game-inventory/README.md));
- `creature`: what a creature is made of, naming its `creature_health` and `hit_immunities`
  ([xrf-game-health](crates/xrf-game-health/README.md)), its `creature_body`
  ([xrf-game-collision](crates/xrf-game-collision/README.md)), its `creature_perception`, `creature_stagger` and
  `creature_attack` ([xrf-game-behaviour](crates/xrf-game-behaviour/README.md)) and its `creature_locomotion`
  ([xrf-game-navigation](crates/xrf-game-navigation/README.md));
- `armor`: what an outfit or helmet protects its wearer from ([xrf-game-health](crates/xrf-game-health/README.md));
- `weapon`, `weapon_hud` and `ammo`: everything of a firearm, how it is drawn in the player's hands, and what a round
  does to its shot ([xrf-game-weapons](crates/xrf-game-weapons/README.md)).

`xrf-game export-definition-docs <dir>` writes how to write each of them, from the declarations the game reads the files
by. It needs no tree:

- `index.md`: how any definition is written, with every kind;
- `<kind>.md`: every field of the kind, with what it takes, its bounds and unit, and what leaving it out means;
- `templates/<kind>.ltx`: a definition to copy, its required fields left empty and every other a comment at its default.

It writes over files of the same names. Keep `<dir>` out of a tree's `definitions`, where the game would read the
templates.

`xrf-game import-definitions <root>/definitions --root <root>` writes them from a tree's X-Ray configs
([xrf-game-definition-import](crates/xrf-game-definition-import/README.md)), with `--force` over those already there.
A tree without them has no items, armour or firing weapons, and its creatures neither move, attack nor take harm. The
log warns of it at the start.

## Controls

Mouse look is grabbed at `input.sensitivity` (0.0025 rad per count). Keys come from the tree's
`configs\default_controls.ltx` (`bind` and `bind_sec` lines), or from Call of Pripyat's defaults when the file is
missing.

| Key                       | Action                                                                                                   |
| ------------------------- | -------------------------------------------------------------------------------------------------------- |
| W, A, S, D                | Move.                                                                                                    |
| Space                     | Jump; rise while flying.                                                                                 |
| Left Ctrl                 | Sink while flying.                                                                                       |
| Left Shift                | Walk; fly faster.                                                                                        |
| X                         | Toggle sprint.                                                                                           |
| Q, E                      | Lean left or right while held, or toggle with `input.lookout_toggle`.                                    |
| F                         | Take the item you look at within 2 m, or search an open box or a dead stalker or trader.                 |
| G                         | Drop the item in hand 0.5 m ahead. Never drops quest items or persistent-slot items such as the knife.   |
| 1 to 6                    | Take a slot in hand or put it away.                                                                      |
| Left / right mouse button | Fire / aim down the sights.                                                                              |
| R, Y                      | Reload; reload with the next ammo type.                                                                  |
| 0, 9                      | Next / previous fire mode.                                                                               |
| F1 to F4                  | Use quick slots 1 to 4.                                                                                  |
| I                         | Open or close the inventory. The game keeps running under it, as in X-Ray.                               |
| N                         | Switch between walking and flying (noclip).                                                              |
| F5, F9                    | Quick save; load the last save.                                                                          |
| F12                       | Take a screenshot: the world alone, or the window with the tools in tools mode.                          |
| Pause/Break               | Pause or resume.                                                                                         |
| Grave (`` ` ``)           | Open the console drawer.                                                                                 |
| F10                       | Toggle tools mode. Development runs only.                                                                |
| Escape                    | Close the topmost thing: drawer, tools mode, inventory or search, menu, free camera; else open the menu. |

Notes:

- **Taking** picks the nearest free-standing item within 1 m of the view ray, unless a solid face is in the way.
  Passable faces such as bushes do not block it. The target is found at the tick the press lands, so a replay of the
  recorded press finds the same item.
- **Searching** opens a window with your items beside the holder's, with take, put and take-all buttons. It closes
  when the holder is out of reach.
- **Quick slots** each name an item section. Using one takes the first item of that section with uses left, from the
  belt first, then the ruck. Console `inventory quick_slot <1-4> <section|none>` sets a slot.
- **Mouse buttons** are named `mouse1` to `mouse5` (left, right, middle, back, forward) in bindings.
- **Your own bindings** (console `bind <action> <key>`, its second key with `second` after the key, stored as
  `input.bindings` and `input.bindings_secondary`) override the tree's keys. The settings file keeps only your
  overrides.

## HUD

The HUD shows on the actor's own view, never over the menu or a loading screen:

- **Bottom left:** health (marked while bleeding), stamina, satiety and radiation bars, with active effects, their
  stacks and seconds left above them.
- **Bottom centre:** the quick slots, each with its number, section and how many you carry.
- **With a firearm drawn:** the crosshair from `[hud_cursor]`, widened by current dispersion and hidden while aiming.
  Bottom right shows loaded and carried rounds, the fire mode (`A` for automatic, else shots per pull) and the ammo
  section.

Console `weapon` prints the drawn weapon's state, recoil included, between two ticks. Its verbs (`weapon fire`,
`weapon reload`) act like the matching keys.

## Console

Grave opens the console drawer, in release runs too. There it refuses development commands, and F10 answers that tools
mode is one. A line is either a command with arguments or a dotted setting path: the path alone shows the value, and a
path with a value sets it. The bridge's `game_console` tool runs the same lines. The registry is described in
[xrf-game-console](crates/xrf-game-console/README.md).

- `help` lists commands, each group once with its verbs. `help <command>` shows its syntax and accepted words,
  `help <group>` its verbs, `help <setting>` its value and accepted values. An unknown name suggests the nearest ones.
- A group is a noun with verbs (`time factor`, `saves delete`, `weather set`, `timings tick`). The noun alone either
  shows its state (`time`, `saves`, `alife`, `weather`, `music`, `inventory`, `weapon`) or lists its verbs
  (`settings`, `patrol`, `timings`, `camera`, `log`, `view`). A word that is not a verb is the noun's value.
- A refused word close to a verb gets a suggestion: `time faktor 3` answers `did you mean 'time factor'?`. Close means
  at most two edits, or one for verbs of four letters or fewer; swapping two neighbouring letters counts as one edit.
- Tab completes command and group names, then a group's verbs, setting names and argument words.
- A command that changes the game goes to the game loop and answers once a tick takes it, or with
  `Not taken: <reason>`. While paused it answers `Taken once the game steps again`. If the tick then refuses it, the
  line shows again with `Not taken: <reason>` and a warning is logged.
- A line with no answer within 20 s answers that the game did not respond, so a stuck loop never blocks later lines.
- Every line is logged at debug level under `xrf_game::console::line`.

Commands worth knowing:

| Command                                      | Effect                                                                    |
| -------------------------------------------- | ------------------------------------------------------------------------- |
| `start <spawn> [seed] [difficulty]`, `stop`  | Start a new game (stopping the current one), or return to no game.        |
| `rules difficulty [difficulty]`              | Show or set the running game's difficulty, which its saves keep.          |
| `travel <level>`                             | Move the actor to another level, as X-Ray's `jump_to_level` does.         |
| `save [name]`, `load [name]`                 | Save the game, or load a save; without a name, a quick save or the last.  |
| `saves`, `saves delete <name>`               | List the saves, or delete one with its backup.                            |
| `status`, `alife`, `hooks`                   | Show the game, A-Life or the script hooks.                                |
| `find <text> [count]`                        | Find objects by name, section, class, story id or id.                     |
| `inspect <id>`                               | Open the inspector on an object.                                          |
| `camera goto <id>`                           | Fly the free camera to an object.                                         |
| `patrol walk <id> [patrol] [continue\|stop]` | Walk a creature or squad along a spawn patrol; without a patrol, stop it. |
| `launch <id> <up> [forward]`                 | Throw an online creature off its feet, in m/s up and the way it faces.    |
| `knockdown <id> [forward] [up]`              | Knock a creature or the player down, in m/s; it gets up again.            |
| `stagger <id>`                               | Have a creature stagger as if hits wore it down.                          |
| `blast <section> <x> <y> <z>`                | Set off a section's blast at a place; it hurts and throws who it reaches. |
| `patrol list [count]`                        | List the level's patrols, nearest first.                                  |
| `alife events [count]`                       | Show recent A-Life switches.                                              |
| `log level [target] [level\|default]`        | Show or set the log level for all targets or a prefix.                    |
| `settings list [part]`, `settings save`      | List the settings, or save those changed.                                 |
| `hud [part] [on\|off]`                       | Show or hide the HUD or a part. See [Hiding the HUD](#hiding-the-hud).    |
| `time [hh:mm]`, `time factor [factor]`       | Show or move the time of day, or its game seconds a second.               |

## Developer tools

F10 toggles tools mode, which shows a menu bar across the top. While tools mode, the console drawer or the menu is
open, the tools hold the keyboard and mouse. A frame readout (top left) and a camera readout (bottom right) are always
shown. The tools themselves live in [xrf-game-devtools](crates/xrf-game-devtools/README.md).

The menu bar runs console lines:

- **General:** save settings, window input, screenshot, screenshot with tools, quit.
- **Panels:** open or close a panel.
- **Time:** pause, step 1, 10 or 100 ticks.
- **View:** free camera, each `draw` kind, the common debug views.

`panel <name> [on|off]` opens or closes a panel; `panel` alone lists them. Open panels are forgotten on exit.

| Panel       | Shows                                                                                                                    |
| ----------- | ------------------------------------------------------------------------------------------------------------------------ |
| `graphics`  | Frame, loop and main-thread timings, render passes, memory, and editable render settings.                                |
| `alife`     | A-Life state, the 50 nearest online objects and squads, and the 50 newest events. Click a row to inspect it.             |
| `weather`   | Day and weather, cycle and effect controls, pause and step, time of day and time factor.                                 |
| `inspector` | One object as the registry holds it; for a creature, also what weighs its hits and what it remembers.                    |
| `audio`     | Audio settings (volumes, background share), listener, voices, music track choice, ambient channels, mixer and acoustics. |
| `paths`     | How creatures sent somewhere get on, who sends each, and who is in its way. Click a row to inspect it.                   |
| `falls`     | Creatures knocked down, dead or worn by hits: what each does and waits for, and how near it is to staggering.            |

In tools mode, a left click on the view selects the object under the cursor in the inspector.

### The menu

`menu [on|off]` opens a centred menu over the game and pauses it. Over a running game it offers Resume, New game, Stop
game and Quit; with no game, Start and Quit. With no game the menu is always shown; while a level loads, it is hidden
and `menu` is refused.

Each button runs a console line, shown as its hint. The exception is Difficulty, beside Start and New game: it sets the
difficulty of the game they start (`start all <difficulty>`). It shows stalker until clicked, and each click selects
the next difficulty. A game that fails to open returns to the menu and shows the error. Tools mode hides the menu
window; the drawer and F10 still work over it.

## Window input

`--window-input` or console `window_input [on|off]` sets whether the window's keyboard, mouse and gamepads play. With it
off:

- every held key and button is released, and the cursor is freed;
- a notice in the top right says how to get input back;
- only closing the window and the takeover chord **Ctrl+Shift+F10** reach the game. The chord turns window input back
  on, and bridge input cannot press it.

Agents turn input off for tests and captures, so input reaching the focused window cannot move the player. The status
read reports the state as `windowInput`.

## Hiding the HUD

Console `hud [part] [on|off]` hides HUD parts for a clear view or a capture. It works in release runs too.

| Part         | Covers                                                |
| ------------ | ----------------------------------------------------- |
| `indicators` | Condition bars and effects, quick slots, ammo readout |
| `crosshair`  | The crosshair                                         |
| `weapon`     | First-person hands and the weapon in them             |

`hud` alone lists the parts, `hud weapon` toggles one, and `hud off` or `hud on` sets all. The inventory and search
windows are not affected. The setting changes nothing in the simulation, persists across levels and games, and is
forgotten on exit. The status read and capture metadata list hidden parts as `hudHidden`.

## Hidden window

On macOS a window that is covered, minimised or on another Space is hidden, and by default the game draws nothing into
it. A load then ends once the level is ready instead of on its first settled frame. A window capture waits for the
window to show and fails after 10 s; a `clean` capture is refused.

`--draw-hidden` keeps drawing a hidden window's frames into an offscreen image of the window's size, at the background
frame rate, without presenting them. Loads settle and captures work as if the window were visible. The game holds a
process activity meanwhile, so App Nap does not throttle it. The MCP bridge starts the game with this option, and the
status read reports it as `drawHidden`.

On Windows only a minimised window is hidden. It has no client area, so it draws nothing either way.

## No window

`--offscreen` opens no window and needs no display, so checks run without popping up on a desktop or on a machine with
nobody logged in. A GPU is still required. The game draws into an image at the resolution its settings select, at the
background frame rate. The menu, loads, captures, recordings and the control endpoint work as usual. Window input starts
off and full screen is ignored. The status read reports it as `offscreen`. It cannot be combined with `--draw-hidden`.

## Free camera

`camera free [on|off]` starts a free flight from the current view, or ends it. Escape also ends it. While flying:

- the movement keys fly the camera, starting at noclip speed; the mouse wheel doubles or halves the speed between 0.5
  and 160 m/s;
- the actor stands still, and the view, sound listener, streaming and inspector all follow the camera;
- A-Life still switches objects around the actor, so objects far from the actor are not drawn however far you fly;
- a cyan post and ring mark where the actor stands.

- `camera goto <id>` places the free camera 4 m from an object and 2 m up, looking at it.
- `camera pose <x> <y> <z> [<tx> <ty> <tz>] [free] [fade]` moves the actor as a recorded command, or with `free` moves
  the free camera at once.

The camera verbs are development commands, so only development runs fly. The free camera works while paused and during
a replay.

### Camera jumps

Each drawn frame reports the camera jump since the previous frame:

- a snap: a pose change within 10 m;
- a cut: a farther pose change, a level change, a load, or leaving or repositioning the free camera.

Starting the free camera is not a jump, since it continues from the current view. The view passes the jump to the
world (`WorldHostView::jump`): the renderer measures no motion across it and resets its histories on a cut, and the
sound listener crosses it at zero speed. Each drawn object also reports its own teleport since the previous drawn
frame, including ticks no frame drew.

The actor's view adds a head bob while moving and a short camera animation when a move starts, from the tree's
`[bobbing_effector]` and `anims\camera_effects\actor_move`.

## Pausing and stepping

- `pause [on|off]` holds or releases the developer pause. With no argument it toggles.
- `step [ticks]` runs that many ticks (default 1, at most 360,000), then pauses. A pause during a step stops it.
- The Pause key, the Time menu and the weather panel run these lines. The menu holds its own pause, so closing it does
  not undo yours.

While paused, A-Life, physics and game time stop; drawing, panels, the console and sound keep running. Movement, use,
inventory and weapon keys do nothing. Held keys, the trigger and the sights are released until pressed again. A click
in an open window is taken at the next tick. Losing window focus never pauses. Pauses and steps are not recorded. The
readout shows `Tick 4210 · paused` or `Tick 4203 · stepping to 4210`.

## Drawing and debug views

`draw [kind] [on|off]` draws A-Life and level data into the view. All kinds start off and are never saved:

| Kind      | Draws                                                                              |
| --------- | ---------------------------------------------------------------------------------- |
| `squads`  | Squads (magenta with a member online, purple without), with a line to their smart. |
| `smarts`  | Smart terrains as blue 15 m posts.                                                 |
| `switch`  | The A-Life online and offline distances around the actor (green and red rings).    |
| `graph`   | Game graph vertices and edges.                                                     |
| `volumes` | Smart terrain, restrictor, anomaly and level changer volumes.                      |
| `ladders` | Ladder boxes in yellow, with their climbing side and points in white.              |
| `paths`   | Ways of creatures sent somewhere: teal, orange making way, red blocked or failed.  |
| `falls`   | Joints of bodies off their feet: red falling, orange lying, white rising, grey dead. Violet marks a stagger. |

The renderer draws no world text, so these have no labels. The status read lists the drawn kinds as `drawn`.

`view debug [view|off]` shows a renderer debug view instead of the normal picture: AI map missing links and covers,
albedo, normals, light, shadow cascades, overdraw and more. `view debug` alone lists them. AI map views use the map
loaded when the level opened. The status read reports `debugView`.

## Screenshots

Console `screenshot [clean|tools]`, F12, the General menu and the bridge's `game_capture` take a screenshot.

- `clean` (the default) is the world alone, without panels or overlays. A debug view is kept, as it is the picture.
- `tools` is the window as shown, panels included. F12 takes `tools` in tools mode and `clean` otherwise.
- Screenshots save as `appdata/screenshots/ss_<date>_<time>_(<level>).png`; bridge captures go to `appdata/captures/`.
  Existing files are never overwritten.
- Each PNG carries the game state (`GameScreenshotMetadata`) as JSON in an `iTXt` chunk named `xrf-game`.
- Writing happens on a separate thread, so the game never waits for it. At most eight shots can queue.

Screenshots work while paused, from a free camera and during a replay. They are never recorded.

## Saves

F5 and F9, console `save [name]` and `load [name]`, and the menu's Load last save button save and load the game. The
menu's Saves window lists every save with its thumbnail, level, time of day and age, scrolling past five entries. It
loads or deletes a save after asking, and saves the current game under a typed name. Console `saves` and
`saves delete <name>` do the same. The listing reads save headers and decodes thumbnails off the main thread.

**Names and files.**

- A name is the rest of the line, spaces included, up to 64 characters, compared without case. It is stored in the
  save's header.
- The file is `appdata/saves/<slot>.xrfgs`. The slot is the name reduced to characters every host accepts
  (`Before the Bridge` becomes `before_the_bridge`). Saving under an existing name replaces that save.
- The previous write is kept as `<slot>.xrfgs.bak`, which a load reads when the save is damaged.
- Without a name, a save overwrites the oldest of `Quick save 1` to `Quick save 3` (slots `quicksave_1` and on), and a
  load takes the most recent save of any kind, as X-Ray's `load_last_save` does.

**Saving and loading.**

- A save copies the state between two ticks, then encodes, compresses and writes it on its own thread, so the game
  pauses only for the copy. The next drawn frame becomes the thumbnail, read back only after the save is accepted.
- A load reads the save off the main thread. If the game plays the save's spawn and level, the state is replaced
  between two ticks and the game continues from the save's tick. Otherwise the save opens as a new game on its spawn,
  starting on the spawn's first level.
- A save written by this build with the same game data must reproduce its recorded digest, or the load is refused. A
  save from another build, spawn, level or game data loads with one warning per difference; entries naming game data
  that no longer exists are dropped and listed.
- Saves work while paused. A recording stores each load with the state it installed, and the replay loads it at the
  same tick. A replay loads no other save until it ends. A recording of a game opened from a save starts from that
  save, as does its replay.

## Weather, music and grass

None of these affect the game state; they are never recorded or saved.

- **Weather:** the game plays the level's first weather cycle. `weather`, `weather list`, `weather set` and
  `weather fx` show and change it.
- **Music:** level music follows the world schedule. `music`, `music list` and `music set <track>|auto` show and steer
  it, also during a replay.
- **Grass** bends around the camera, walking creatures and your shots. `view.grass.bending.*` sets how it bends and
  `world.grass.*` sets what bends it.

## Recording and replay

A recording reproduces a session exactly, for debugging. It is not a save, though it keeps the saves the session
loaded.

```powershell
cargo make run-game start all 7 --root <tree> --record session.jsonl
cargo make run-game load quicksave_1.xrfgs --root <tree> --record session.jsonl
cargo make run-game replay session.jsonl --root <tree>
cargo make run-game verify session.jsonl --root <tree>
```

- `--record` writes one JSON value per line, in this order:
  - a header: format version, spawn, seed, rules such as the difficulty, mode, tick rate, and the state's fields such
    as `world.stores.intents`;
  - the full save the game opened from, when started with `load`;
  - each command with its tick;
  - a state digest every 100 ticks, with a 32-bit value per field;
  - each load (F9, `load`, the Saves window) with the full save it installed; ticks then continue from the save's;
  - the end tick.

  A crash loses at most one second.

- `replay` plays the recorded commands with live input ignored and compares every digest. The log reports
  `The replay followed its recording to its end at tick N: all M state digests matched`, or the tick of the first
  mismatch and the fields that moved there. A header naming no rules is refused at its line. Live input resumes after
  the end.
- `replay <old> --record <new>` records a replay again with this build's digests. Use it after a change that moves
  the digests on purpose.
- With `--paused`, the replay starts held and you step it with `step`.
- `verify <file>` checks a recording on the server alone, with no window, renderer, audio, settings or control
  endpoint, so presentation logs nothing. It opens the recording's game, steps it back to back to the recording's end,
  and exits with the verdict's code, like `replay --exit-at-end`. It takes `--record` and `--save-every`.
- `--save-every <ticks>` tests save and load. Every that many ticks until the replay ends, the state is written as a
  full save file in memory, read back, and loaded in place between two ticks. The replay's digests after each load
  show whether the loaded game continues exactly as the saved one would.
  - A load must be lossless: the file reads, the reader skips, defaults and drops nothing, and the loaded state has
    the saved digest.
  - A lossy load stops the game with exit code 1, names the differing fields, and keeps the save beside the recording
    as `<recording>.tick-<n>.xrfgs`.
  - The recording's own loads restart the tick count.
  - A replay that never reaches a multiple of the period is refused.

A recording replays only on the machine and build that made it, since math functions such as `sin` and `exp` differ
between platforms. The format stays at version 1, with no compatibility promise until the first release. A recording
covers one game and ends when that game stops.

`crates/xrf-game-state/src/tests/game_state_digest.rs` pins the digest of a fixed flight. When it changes, re-record
kept replays.

## Shader overrides

The renderer's shaders are built into the game, and the release archive also ships their sources in
`gamedata\shaders\xrf`. On start, the game reads that directory through the tree:

- a file that differs from the built-in copy replaces that shader module;
- a file with no matching module is ignored with a warning;
- a module whose override fails to compile, or no longer matches the game's bindings, falls back to the built-in copy
  and logs the file names.

`export-shaders` writes the built-in sources as a starting point for edits.

## Files

The game keeps its files in `appdata/` beside the executable when that directory is writable, as X-Ray does, else in
the user's local data directory (`com.xrf.game`). The editor shares `appdata/`.

| Path                            | Contents                                                            |
| ------------------------------- | ------------------------------------------------------------------- |
| `settings.ltx`                  | Settings unlike the preset's. Saved on quit and by `settings save`. |
| `logs/`                         | `xrf-game.<UTC start>.<process>.log`, shared with the editor.       |
| `screenshots/`, `captures/`     | Screenshots and bridge captures.                                    |
| `crashes/<UTC time>.<process>/` | Crash reports. The newest 10 are kept.                              |
| `cache/game/`                   | The renderer's pipeline cache.                                      |

A run that ends in a panic, or a game's run that ends in an error, saves a crash report: `report.txt` (version, system, command line, the error and
the backtrace) plus copies of the log and `settings.ltx`. When someone is watching, the game also shows an error dialog
with the report's directory. A panic exits with code 101.

Logs go through [xrf-logging](../../crates/xrf-logging/README.md). `log level` starts from `RUST_LOG` and filters both
the file and the drawer.

## Profiling

The `tracy` feature turns every profiling scope into a Tracy zone through
[xrf-profiler](../../crates/xrf-profiler/README.md). `tracy-memory` adds allocations with call stacks, for memory work,
not timing. Both use the `tracy` profile (release with line tables, in `target/tracy`):

```powershell
cargo make build-game-tracy
cargo make run-game-tracy start <spawn> --root <tree>
cargo make run-game-tracy-memory start <spawn> --root <tree>
```

Connect Tracy 0.14, then run. Scopes are coarse: per tick and system on the loop thread (`loop tick`, `movement`,
`alife`, ...), per stage on the main thread (`main iteration`, `main draw`, ...), and per stage while loading
(`load level`, `load physics`, ...). Without the feature, the scopes compile to nothing.

Timings are also available without Tracy: console `timings tick` and `timings main`, the graphics panel and the status
read show the latest, mean and worst cost of each tick, system and main-thread stage over the last second.

## How it fits together

Two threads do the work:

- **The game loop** steps the game state 100 times a second on its own thread
  ([xrf-game-loop](crates/xrf-game-loop/README.md)). Everything that changes the game is a `GameCommand` sent through
  `GameLoop::send`: a creature's `Control`, which the player's keys and windows send for the player alone
  (`GameSimulation::send_player`), or a `World` change such as a pose, game time or a level. Each tick publishes a frame
  (camera, poses, input, the firearm in hand) and events (sounds, shots, A-Life switches). The HUD and the player's
  windows subscribe to models the loop rebuilds only as what they show changes (`GameLoop::subscribe`): the running
  game holds the HUD's, a search window its holder's while open.
- **The main thread** reads those frames, draws, plays sound and handles input through a stack of layers, topmost
  first: the control endpoint (with `--mcp` or `--listen`), the developer tools, then the player. It sleeps until input
  arrives or something is due.

Everything else is presentation: weather, music, panels, drawing, the free camera, pause, screenshots and window input.
Presentation sends the loop nothing and is never recorded, so it works while paused and during a replay. This split
lets recordings replay exactly.

Data lives for one of three spans:

- **The run:** the window, the renderer and the mounted tree with its configs, materials and audio.
- **The game:** the seed, game time, object registry, A-Life, the player and the script hooks. `stop` drops it.
- **The level:** the physics world, obstacles, navigation grid and the level view. `travel` replaces it.

### Crate tiers

The game's crates live in `crates/`. Each declares its tier as `tier` under `[package.metadata.xrf]` in its manifest.
`src/tests/game_crate_tiers/` fails when a crate:

- declares no tier;
- depends on a tier its own may not name;
- is in one of the six simulation tiers and reaches a windowed crate (renderer, audio, the window, egui) through
  normal dependencies;
- is below the tools tier and depends on the bridge's wire;
- is below the server tier and depends on a crate that opens a tree (`xrf-vfs`, `xrf-ltx-project`,
  `xrf-level-source`, `xrf-session`).

**Foundation**, naming only foundation crates:

- [xrf-game-loop](crates/xrf-game-loop/README.md): the fixed-rate loop, pausing, recording, frames for presentation.
- [xrf-game-objects](crates/xrf-game-objects/README.md): the object registry and ids.
- [xrf-game-archive](crates/xrf-game-archive/README.md): the save and digest encoding every saved part of the state
  uses.
- [xrf-game-archive-derive](crates/xrf-game-archive-derive/README.md): `#[derive(Archived)]` for saved state.
- [xrf-game-world](crates/xrf-game-world/README.md): the world state: per-object stores and random streams.
- [xrf-game-config](crates/xrf-game-config/README.md): typed config reading with logged issues.
- [xrf-game-definition](crates/xrf-game-definition/README.md): the game's definitions, each kind declared once in Rust
  and read from layers of LTX files.
- [xrf-game-definition-derive](crates/xrf-game-definition-derive/README.md): `#[derive(Definition)]` and
  `#[derive(DefinitionChoice)]` for a kind's struct and its choices.
- [xrf-game-hooks](crates/xrf-game-hooks/README.md): typed hooks that scripts can replace.
- [xrf-game-graph](crates/xrf-game-graph/README.md): the game graph and patrol paths.
- [xrf-game-save](crates/xrf-game-save/README.md): save files and the save directory.
- [xrf-game-command](crates/xrf-game-command/README.md): the command model every caller declares and calls a command
  by: its signature, values, help, schema and typed answer.
- [xrf-game-command-derive](crates/xrf-game-command-derive/README.md): `#[derive(CommandArguments)]` and
  `#[derive(CommandAnswer)]` for a command's arguments and answer.
- [xrf-game-console](crates/xrf-game-console/README.md): the console command registry.

**Vocabulary**, naming foundation crates, never each other:

- [xrf-game-contract](crates/xrf-game-contract/README.md): what systems tell each other: intents, shots, hits, sound
  cues.
- [xrf-game-attributes](crates/xrf-game-attributes/README.md): creature attributes with modifiers.

**System**, naming foundation and vocabulary crates, never another system or a behaviour crate:

- [xrf-game-alife](crates/xrf-game-alife/README.md): online and offline switching, the offline schedule.
- [xrf-game-simulation](crates/xrf-game-simulation/README.md): start squads, smart terrains, character picks.
- [xrf-game-movement](crates/xrf-game-movement/README.md): walking, flying, jumping, leaning, ladders, knockback and
  knockdown.
- [xrf-game-navigation](crates/xrf-game-navigation/README.md): creatures following patrols and squads in formation,
  their paths, and how they pass each other.
- [xrf-game-collision](crates/xrf-game-collision/README.md): props and creatures as physics obstacles.
- [xrf-game-animation](crates/xrf-game-animation/README.md): which motion each creature plays.
- [xrf-game-body](crates/xrf-game-body/README.md): creature hit boxes posed for hit tests, and ragdolls.
- [xrf-game-weapons](crates/xrf-game-weapons/README.md): the player's firearms.
- [xrf-game-ballistics](crates/xrf-game-ballistics/README.md): bullets in flight, and blasts.
- [xrf-game-health](crates/xrf-game-health/README.md): damage, armour, wounds and death.
- [xrf-game-effects](crates/xrf-game-effects/README.md): timed effects from items such as food and medkits.
- [xrf-game-vitals](crates/xrf-game-vitals/README.md): stamina, hunger and alcohol.
- [xrf-game-inventory](crates/xrf-game-inventory/README.md): inventories, searching, item use, quick slots, supplies.
- [xrf-game-death](crates/xrf-game-death/README.md): death loot and corpse release.
- [xrf-game-sound](crates/xrf-game-sound/README.md): footstep, jump and landing sounds.
- [xrf-game-script](crates/xrf-game-script/README.md): per-object script data.

**Behaviour**, naming foundation, vocabulary and system crates, never another behaviour crate or the state:

- [xrf-game-behaviour](crates/xrf-game-behaviour/README.md): what creatures remember of who struck them and whom they
  heard, and what they decide to do: the fixed attack controller, how monsters
  strike and leap, and how hits stagger them.

**Composition**, naming the four tiers above:

- [xrf-game-state](crates/xrf-game-state/README.md): the simulation composed: state, phases, a new game's start, its
  saved form.

**Server**, naming the five tiers above and server crates, with no window and no transport:

- [xrf-game-server](crates/xrf-game-server/README.md): the simulation's side with no window: the tree mounted, games
  opened, recorded, replayed and saved, the reads of the running game every caller asks, and the A-Life history.

**Presentation**, naming the simulation's tiers and presentation crates:

- [xrf-game-settings](crates/xrf-game-settings/README.md): presets, the settings file and the settings store.
- [xrf-game-platform](crates/xrf-game-platform/README.md): the window and input over SDL 3.
- [xrf-game-overlay](crates/xrf-game-overlay/README.md): the single egui host for every screen.
- [xrf-game-ui](crates/xrf-game-ui/README.md): the player's screens: HUD, inventory, search, menu.
- [xrf-game-presentation](crates/xrf-game-presentation/README.md): the game's presentation: the play cycle and its
  layers, the console with every system's commands, input, screens and the overlay's player half, loading, saves,
  sound, weather, visuals, the renderer's view and the camera with its reads.

**Tools**, naming every tier but the root:

- [xrf-game-definition-import](crates/xrf-game-definition-import/README.md): definition files written from a tree's
  X-Ray configs.
- [xrf-game-devtools](crates/xrf-game-devtools/README.md): readouts, the console drawer, the menu bar and panels.
- [xrf-game-endpoint](crates/xrf-game-endpoint/README.md): the game side of the agent control endpoint.
- [xrf-game-tools](crates/xrf-game-tools/README.md): the developer tools the game is assembled with: the control
  endpoint's layer, the panels and menu bar, drawing, timing, memory, the screenshot writer, the overlay's developer
  half (the drawer, the tools' keys, readouts, panels and menu bar) and the reads only they answer.

**Root**, this crate, naming every tier: arguments and launch plan, the description, directories, crash reports,
logging, the process from its command line to its exit code (`src/process/`), and the runs' assembly in `src/run/`, a
file for each run. A run in a window builds the console with the tools' commands, starts the endpoint and stacks the
layers. `src/tests/game_module_direction.rs` fails if any other root file names a tools crate.

The game's overlay in presentation holds the player's half (HUD, inventory, search, menu and screens). It reaches the
tools only through the `GameOverlayTools` hooks; `()` implements them for a game without tools.

## Control endpoint

With `--mcp` or `--listen`, the game takes requests from the [xrf-game-mcp](../xrf-game-mcp/README.md) bridge through
[xrf-game-endpoint](crates/xrf-game-endpoint/README.md). The bridge's tools map to these requests:

| Request    | Does                                                                                                               |
| ---------- | ------------------------------------------------------------------------------------------------------------------ |
| `input`    | Plays keys and mouse as if from the window; answers after the last step runs.                                      |
| `command`  | Runs an exposed command with values, as `game_pose` runs `camera pose`.                                            |
| `describe` | Answers the game's description with the run's level (`development`).                                               |
| `wait`     | Waits for a tick, game time, a log line or a flow stage (`menu`, `loading`, `playing`).                            |
| `capture`  | Takes a screenshot and answers its path, size and metadata.                                                        |
| `console`  | Runs a console line.                                                                                               |
| `read`     | Answers a developer panel's reading as JSON: status, A-Life, events, find, object, paths, falls, frame, weather or sound. |
| `quit`     | Quits.                                                                                                             |

- `command` validates the call like the console does: a name the description offers no tool for, or values the
  command's signature refuses, are refused in the console's words. `camera pose` moves the actor, answers at the tick
  that takes it, and is refused during a replay; with `free` it moves the free camera and answers at once.
- The description is built once at start from the console the play cycle runs, exactly as `help --json` prints it.
  Its digest and the run's level go into `ready` and `attach.json`, and the bridge lists only the tools that level
  offers.
- Each read is declared once in [xrf-game-tools](crates/xrf-game-tools/README.md) with its arguments. The description
  lists them, and the game validates a call against that declaration.

When a bridge disconnects, the game releases every key it held and drops its unanswered requests. A console line, read
or capture waits at most 35 s, longer than the bridge's own 30 s timeout.

Every read follows these rules, enforced by tests:

- every field is present, an unknown value is `null`, and a list is always a list;
- a missing value can have a reason in a field beside it named with `Absent` (`reportAbsent`), `null` when the value
  is there;
- every number names its unit (`positionM`, `headingDeg`, `worstUs`, `widthPx`) unless it is a count, id, tick or ratio.

## Checks

From the repository root:

```sh
cargo test --locked -p xrf-game        # the binary
cargo test --locked -p xrf-game-state  # the simulation and its digest pins
cargo make check-game                  # tests and Clippy for every game crate
```

Opening, drawing and closing a level are checked by running the game on a tree.
