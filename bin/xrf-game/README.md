# xrf-game

The native game, an early prototype. It starts a new game in the world of an X-Ray game tree, as X-Ray's `start` command
does, shows the actor's level in a window, and lets you walk the actor or fly a free camera.

This crate holds the command line, the game's description, directories, crash reports, logging and the assembly of each
run. The rest is in the crates listed under [Crate tiers](#crate-tiers).

## Quick start

```powershell
cargo make build-game
cargo make run-game start --root C:\Games\stalker
```

`build-game` builds the game and its MCP bridge with the `dev-optimized` profile into `target/dev-optimized`. `run-game`
runs that build and passes every argument after the task name to the game.

## Command line

The game takes a verb and its own arguments. With no verb it opens on its [menu](#the-menu).

| Command                                  | Runs                                                                                                                              |
| ---------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| `xrf-game [window options]`              | The menu, with no game running. `--mode walk\|fly` sets how every game it later starts moves.                                     |
| `xrf-game start [seed]`                  | A [new game](#a-new-game). `--game <name>` starts another than the default one.                                                   |
| `xrf-game load <file>`                   | A game from a save file, with the save's seed and difficulties.                                                                   |
| `xrf-game replay <file>`                 | A recording replayed in the window, with its seed and mode, then played on.                                                       |
| `xrf-game verify <file>`                 | A recording replayed fast-forwarded to its end with no window; exits with its verdict.                                            |
| `xrf-game console [file\|-]`             | [Console lines](#console-without-a-window) from a file or standard input, with no window.                                         |
| `xrf-game run-scenarios <path...>`       | [Scenarios](#scenarios) of files played with no window; exits with their verdict.                                                 |
| `xrf-game validate-configs [--json]`     | A [check of the tree's configs](#checking-configs), with no game.                                                                 |
| `xrf-game time-to-kill [--json]`         | The [shots and seconds that guns take to kill](#time-to-kill), from the definitions, with no game.                                |
| `xrf-game import-xray-definitions <dir>` | [Definition files](#definition-files) written from the tree's X-Ray configs, sounds and spawn. `--force` replaces existing files. |
| `xrf-game export-shaders [directory]`    | The built-in shaders written as `.wgsl` files (default: `gamedata\shaders\xrf` under the tree).                                   |
| `xrf-game export-schemas <directory>`    | The [schemas](../../crates/xrf-ltx-schema/README.md) of the definitions this build reads, a file for each kind.                   |
| `xrf-game help [--json]`                 | The help, or with `--json` the game's description.                                                                                |

Options go after the verb. The window options go with the menu, `start`, `load` and `replay`.

| Option                    | Verbs                     | Effect                                                                                                                          |
| ------------------------- | ------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `--root <path>`           | all that read a tree      | The game tree: an installation with archives, a directory of volumes, or loose `gamedata`. Default: the executable's directory. |
| `--no-cache`              | all that read a tree      | Neither reads nor writes the game's caches, whatever the settings say.                                                          |
| `--mode walk\|fly`        | menu, `start`, `load`     | Walks on the level collision (default) or flies a free camera. Development runs only.                                           |
| `--game <name>`           | `start`                   | The [new game's](#a-new-game) definition; the one named `default` without it.                                                   |
| `--actor <entity>`        | `start`                   | The creature to play.                                                                                                           |
| `--loadout <name>`        | `start`                   | The items the player starts with.                                                                                               |
| `--fact <fact>[:<value>]` | `start`                   | A fact the game starts with; true without a value. Repeatable.                                                                  |
| `--record <file>`         | `start`, `load`           | Records the started or loaded game. See [Recording and replay](#recording-and-replay).                                          |
| `--record <file>`         | `replay`, `verify`        | Records the replay again with this build's digests, into a new file.                                                            |
| `--save-every <ticks>`    | `replay`, `verify`        | Saves the replay's state in memory every so many ticks and loads it back in place.                                              |
| `--fast-forward`          | `replay`                  | Runs the replayed ticks back to back, without sounds or shot flashes, then continues at normal speed.                           |
| `--exit-at-end`           | `replay`                  | Exits when the replay ends: code 0 if it matched or was recorded again, 2 if it diverged.                                       |
| `--paused`                | `start`, `load`, `replay` | Starts paused; a new game first ticks once, so its objects come online. Development runs only.                                  |
| `--preset <name>`         | window                    | Starts from a settings preset.                                                                                                  |
| `--set <path>=<value>`    | window                    | Overrides one setting for this run without saving it. Repeatable.                                                               |
| `--mcp`                   | window                    | Runs the [control endpoint](#control-endpoint) on standard input and output, as the bridge starts the game.                     |
| `--listen`                | window                    | Runs the endpoint on a loopback port and writes `attach.json` for the bridge's `game_attach`. Ignored with `--mcp`.             |
| `--window-input on\|off`  | window                    | Whether keyboard, mouse and gamepads in the window play (default `on`). See [Window input](#window-input).                      |
| `--draw-hidden`           | window                    | Draws the window's frames while it is hidden. See [Hidden window](#hidden-window).                                              |
| `--offscreen`             | window                    | Draws without a window or a display. See [No window](#no-window).                                                               |
| `--development`           | window, `console`         | Runs as a development run. The default in `dev` and `dev-optimized` builds.                                                     |
| `--no-development`        | window, `console`         | Runs as a release run. The default in a release build. The last of the two wins.                                                |

A release run refuses development features:

- a development option exits with the usage (code 64);
- a development console command, from a line, a key or the bridge, answers `'<command>' is a development command`;
- `help` lists every command and marks the development ones `(development)`.

`xrf-game help --json` prints a description of the build: its verbs, environment variables, console commands, settings,
reads, script functions and kinds of definition, with what each takes, mostly as JSON Schema (`GameDescription` in
[xrf-game-wire](../../crates/xrf-game-wire/README.md)). The [reference](#reference) and tools are generated from it.

### Reference

The documentation site has a page for every verb, group of console commands, group of settings and kind of
[definition file](#definition-files), and one each for the environment variables, the bridge's reads and the script
functions. The site writes them from the description in `packages/xrf-docs/descriptions/game.json`, which
`cargo make generate-docs` regenerates with `xrf-game help --json`. A test fails when it is out of date.

### Exit codes

| Code | Meaning                                                                                            |
| ---- | -------------------------------------------------------------------------------------------------- |
| 0    | The run ended as intended. `help`, `--help` and `--version` too.                                   |
| 1    | The run could not run, or a console line failed.                                                   |
| 2    | A replay that ends the run diverged from its recording, or `run-scenarios` had a scenario fail.    |
| 3    | `validate-configs` found a failure.                                                                |
| 64   | The command line was refused (`EX_USAGE`). The reason and the usage are printed on standard error. |
| 101  | The game panicked.                                                                                 |

An unattended run (`--mcp`, `--offscreen`, `--exit-at-end` or `verify`) whose game fails to start exits with code 1
instead of waiting at the menu.

### Command line validation

The whole command line is checked before the run starts. These are refused:

- an unknown verb or option, or an option beside a verb that does not take it (`--preset` with `verify`);
- a menu option placed before a verb;
- `--offscreen` with `--draw-hidden`;
- `--record` naming the replayed file;
- `--save-every 0`, or `--save-every` beside `--record`, since re-recorded digests may differ and prove nothing.

### A new game

A new game has a seed, a preset of each [difficulty](#difficulties), the creature the player plays, the items it starts
with and the facts it starts with. The menu, the console, the command line and code may each choose any of them. What
they leave out comes from the tree's definitions:

```ini
[new_game.default]
difficulties.gameplay = { difficulty = gameplay, preset = veteran }

[new_game.bandit]
actor = actor_bandit
loadout = bandit
facts.known.fact = met_bandits
```

- The one named `default` is what the menu starts, and gives what a start naming no other leaves out. `game` names
  another. A tree needs none: a new game is then at the default preset of each difficulty, played as the actor placed,
  with its own loadout.
- The console takes the same by name, in any order: `start game=bandit difficulties=gameplay:master facts=met_bandits`.
  The seed may also stand alone, as in `start 7`. The command line has an option for each (`--difficulty`, `--fact`).
- It starts in the one world that the tree's definitions make: their levels, joined, with everything placed there.
- An actor is an entity whose creature is of the type `actor`. It needs its section in `system.ltx`, as `[actor]` is,
  for its visual, character, movement and condition. It stands where the tree places its actor.
- A name that nothing declares, or a value a fact does not take, stops the start and says so.
- The menu offers the presets of each difficulty, and starts what the definitions say when none is picked.

### Difficulties

A tree defines its difficulties, as many as it likes, each with presets to choose from:

```ini
[difficulty.gameplay]
default = stalker
presets.stalker.death_loot = default
presets.master.death_loot = master

[difficulty.my_mod.survival]
default = normal
presets.normal.damage_dealt = 1
presets.hard.damage_dealt = 0.8
```

| Value                   | Is                                                                                                                 | Left out         |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------ | ---------------- |
| `damage_dealt`          | What the damage of the player's shots is multiplied by.                                                            | 1                |
| `damage_taken`          | What every hit on the player is multiplied by, after armour and immunity.                                          | 1                |
| `immunities.<type>`     | The factor on the player's hits of one damage type, such as `burn`: 1 takes them whole, 0 not at all.              | the player's own |
| `killing_hit_threshold` | The health above which a hit that would kill the player spares them.                                               | the player's own |
| `last_chance_health`    | The health a spared player is left with. Keep it at or below the threshold, or each killing hit spares them again. | the player's own |
| `invulnerable_time`     | The seconds a spared player takes no harm.                                                                         | the player's own |
| `death_loot`            | The [loot counts](crates/xrf-game-death/README.md) of what a dead stalker drops, by its name.                      | `default`        |

- An immunity holds for the damage types that derive from the one it names too, but for one that the difficulty or the
  player's own immunities name.
- A tree may define no difficulty at all. A preset has at least one value.
- Only one difficulty may set a value; two that do fail the load.
- A game plays one preset of each difficulty. Saves keep its name, so a rebalanced preset reaches the games played at
  it.
- `rules difficulty <difficulty> <path> <value>` sets one value by hand over the preset. Saves keep it too, and choosing
  a preset of that difficulty drops it.
- A save that names a difficulty or a preset that is gone, or a value that no longer reads, is refused and says which. A
  difficulty that the save lacks starts at its default preset, with a note.

### Console without a window

`xrf-game console [file|-] --root <path> [--saves <dir>]` runs server console commands with no window, renderer, audio,
settings or endpoint. Each line runs after the game has settled, for example `start`, `pause on`, `step 1`,
`travel jupiter`, `status`.

- Standard output carries only each line after `> ` and its answer. The log goes to standard error and the log file.
- It ends at `quit`, at the end of input, or at the first failing line: a failed answer, a game that does not open, a
  failed level change, or a load not settled within 120 s.
- Window-only commands (`weather set`, `camera`, `screenshot`, `menu`) answer that they need a window.
- With `--saves <dir>`, `save`, `saves`, `saves delete` and `load` use the saves in that directory; saves made here have
  no thumbnail. Without it they answer that the run keeps no saves.

### Scenarios

A scenario is a definition that tests the game: a new game, the actions to run in it, and what must then be true.
`xrf-game run-scenarios <path...> --root <tree>` plays the scenarios of each file and directory it names, as fast as
they go. `--name <name>` runs only that one, and is repeatable.

The files stand outside the tree and hold nothing but scenarios. What would be a warning in a game's definitions, such
as an unknown field, is an error in them. A scenario among the tree's own definitions is an
error, so none is published with a game.

```ltx
[scenario.guide_survives_a_hit]
ticks = 500
objects.guide = zaton.guide
script.hit.tick = 100
script.hit.do.1 = { action = hit, entity = guide, damage_type = cut, power = 0.3 }
expect.hurt = { when = by, tick = 110, if = health(guide) < 1 }
expect.alive = { when = always, if = is_alive(guide) }
```

- `objects` gives placed objects the names that the script and the expectations use. `actor` is the player.
- A step of the script runs the actions that rules run, at its tick. The tick that takes it is `tick`, and what it did
  can be seen from `tick + 1` on. An action that the game refuses fails the scenario.
- An expectation is a condition with the `when` it must hold: `at` its tick, `by` its tick, `always` or `never`. `from`
  and `tick` bound the ticks it is asked at, which are all of them without either.
- Each scenario is played twice. The second play starts from a save of tick 1, and is saved and loaded every 100 ticks.
  The two must have the same state there, so a scenario also tests that the game repeats itself and keeps everything in
  a save.
- The game stays on the level it starts on.

A failure tells the tick and the values that were read:

```text
failed guide_survives_a_hit: 500 ticks
  expect.alive at tick 101: 'is_alive(guide)': is_alive(guide) reads false
```

`--json` prints the reports of all scenarios as one array. The run exits 0 when every scenario passed, 2 when one
failed, and 1 when none could be played, such as for a path that is not there or an unknown name.

### Checking configs

`xrf-game validate-configs --root <path> [--json]` reads the tree's configs with the readers a new game uses and lists
every issue in one run. It checks in this order:

1. `configs`: `system.ltx` resolves;
2. `weapons`: the hands' motions, each weapon's motions paired with them, and the actor's accuracy;
3. `entities`: the custom data files of the entities read;
4. `new games`: the actors that new games are played as;
5. `xray sections`: every section that X-Ray makes an object of has an entity, with an item or a creature where the
   section is one. A start of a game does not check it;
6. `definitions`: the definition files, those of every level too, and that a level is declared for each directory of
   them;
7. `models`: the model that each `visual` names has a file, under `models` or X-Ray's `meshes`, or beside the level of
   a placement, the glTF file that its definition names is there, and no `.ogf` in a root of higher priority hides a
   model of ours. A start of a game does not check it;
8. `world`: the graphs of the levels read and join, a new game starts there, every placement is on one of the levels,
   and the placements have the volumes that rules and state machines name. A tree whose definitions declare no level
   skips it, with a warning.

```text
configs\creatures\actor.ltx:41: failure: [actor] disp_base: 'steady' is no number
definitions\items\consumables.ltx:12: warning: [effect.medkit] durration: nothing reads it; did you mean 'duration'?
configs: passed, 0 failures, 0 warnings, 43.7ms
weapons: failed, 1 failures, 0 warnings, 14.0ms
entities: passed, 0 failures, 0 warnings, 0.3ms
new games: passed, 0 failures, 0 warnings, 0.1ms
xray sections: passed, 0 failures, 0 warnings, 2.1ms
definitions: passed, 0 failures, 1 warnings, 0.3ms
models: passed, 0 failures, 0 warnings, 31.6ms
volumes: passed, 0 failures, 0 warnings, 90.2ms
```

- The file and line are where the value is written: the parent's line for an inherited value, the section's header for a
  missing key.
- Configs that do not parse or resolve stop their checks at the first such error. The definition files, the
  models they name and the levels are still checked.
- A failure is a value the game cannot read or use. A warning is a value that reads but has no or less effect; it never
  fails a check.
- `--json` prints an [xrf-report](../../crates/xrf-report/README.md) `Report`. Standard output carries only the report;
  the log goes to standard error and the log file.
- A tree that cannot be checked, such as one with no `system.ltx`, exits 1.

A game started on failing configs logs the failures and plays on with defaults. One whose definition files fail does not
start, and its error lists every failure.

### Time to kill

`xrf-game time-to-kill --root <path>` prints how many shots and seconds each gun takes to kill, for each of its rounds
and each [zone of the body](crates/xrf-game-health/README.md#body-zones). It reads the definitions, starts no game, and
weighs shots and hits by the same code that a game does. Use it to compare guns and armour, and to see what a change of
a definition does.

```text
$ xrf-game time-to-kill --weapon wpn_ak74 --wearing exo_outfit --zone head --zone hands
actor, wearing exo_outfit
weapon    ammo              power  piercing  hands                head
wpn_ak74  ammo_5_45x39_fmj  0.310  0.450     13 in 1.26s - never  13 in 1.26s
wpn_ak74  ammo_5_45x39_ap   0.310  0.650     13 in 1.26s - never  13 in 1.26s
```

A cell has the shots on the bone of the zone that takes the fewest, and on the one that takes the most where they
differ; `never` is a bone where shots do no harm, such as a finger here. `+1r` is a reload on the way.

| Option              | Weighs                                                                                            |
| ------------------- | ------------------------------------------------------------------------------------------------- |
| `--weapon <entity>` | This gun. Repeat it for more. Default: every gun.                                                 |
| `--target <entity>` | Hits on this creature. Default: the player's.                                                     |
| `--visual <name>`   | A stalker with this visual, whose clothes protect it.                                             |
| `--wearing <items>` | The target in these items, with commas between them. Repeat it for more sets. Default: nothing.   |
| `--every-armor`     | The target in nothing, and in each outfit and helmet that it can wear, too.                       |
| `--zone <name>`     | This zone of the body. Repeat it for more. Default: every zone.                                   |
| `--json`            | The same as JSON, with the hits, shots, seconds and reloads of each cell, and `null` for `never`. |

What it assumes:

- The shot leaves a new gun with nothing fitted, all its pellets hit, and no distance slows them.
- Each hit is weighed on an unhurt target in new gear, so wear, bleeding, a last chance, the difficulty and scripts
  count for nothing.
- The first shot takes no time, and the seconds are the waits after it, by the rate of the fire mode that a new gun
  starts in. A game fires on its ticks, so each shot there may wait up to 10 ms longer. Reloads are counted, and their
  time is not.
- A stalker has the lowest rank, and no clothes without `--visual`.
- Only bullets count: no launched round, throw or strike.

### Definition files

Definition files are every `.ltx` under the tree's `definitions` directory, written as
[xrf-definition](../../crates/xrf-definition/README.md) describes. Those in `levels/<level>/` are read with that
level alone. They hold its `patrol` definitions, and the `placement` of each object that exists only while the level is
played, such as a door, a cover, a ladder or a volume. A patrol and a ladder may stand in no other file, while any other
object in another one exists for the whole game. The game reads each of these kinds only from definition files:

| Kind                                                         | Defines                                                            | Read by                                                     |
| ------------------------------------------------------------ | ------------------------------------------------------------------ | ----------------------------------------------------------- |
| `effect`                                                     | An effect put on a creature                                        | [xrf-game-effects](crates/xrf-game-effects/README.md)       |
| `fact`                                                       | A named value of the world, such as an info portion                | [xrf-game-facts](crates/xrf-game-facts/README.md)           |
| `rule`                                                       | What the world does when something happens                         | [xrf-game-script](crates/xrf-game-script/README.md)         |
| `item`                                                       | An inventory item, except how it fires or protects                 | [xrf-game-inventory](crates/xrf-game-inventory/README.md)   |
| `creature_inventory`, `loadout`                              | How a creature carries items; the items it starts with or is given | [xrf-game-inventory](crates/xrf-game-inventory/README.md)   |
| `loot_counts`                                                | How many of each item the dead drop                                | [xrf-game-death](crates/xrf-game-death/README.md)           |
| `creature`, `creature_health`, `hit_immunities`              | A creature, naming its other parts; its health and immunities      | [xrf-game-health](crates/xrf-game-health/README.md)         |
| `damage_type`                                                | What a hit does to a creature, and what weakens it                 | [xrf-game-state](crates/xrf-game-state/README.md)           |
| `body_zone`                                                  | A name for bones that armour, hit scales and staggers list         | [xrf-game-health](crates/xrf-game-health/README.md)         |
| `input_action`                                               | An action for a key, which takes the item of a slot in hand        | [xrf-game-state](crates/xrf-game-state/README.md)           |
| `creature_body`                                              | A creature's body                                                  | [xrf-game-collision](crates/xrf-game-collision/README.md)   |
| `creature_perception`, `creature_stagger`, `creature_attack` | What a creature senses, and how it staggers and attacks            | [xrf-game-behaviour](crates/xrf-game-behaviour/README.md)   |
| `creature_locomotion`                                        | How a creature moves                                               | [xrf-game-navigation](crates/xrf-game-navigation/README.md) |
| `armor`                                                      | The protection of an outfit or helmet                              | [xrf-game-health](crates/xrf-game-health/README.md)         |
| `new_game`                                                   | A way to start a [new game](#a-new-game)                           | [xrf-game-state](crates/xrf-game-state/README.md)           |
| `level`                                                      | A level of the world, and its links to others                      | [xrf-game-state](crates/xrf-game-state/README.md)           |
| `entity`, `placement`, `patrol`                              | What an object is; an object placed in a level; a path in one      | [xrf-game-state](crates/xrf-game-state/README.md)           |
| `weapon`, `weapon_hud`, `ammo`                               | A weapon that fires or is thrown, its view in hand, and its rounds | [xrf-game-weapons](crates/xrf-game-weapons/README.md)       |
| `explosion`                                                  | The blast and fragments of what explodes, such as a grenade        | [xrf-game-ballistics](crates/xrf-game-ballistics/README.md) |
| `projectile`                                                 | The flight of what is thrown or launched, and what ends it         | [xrf-game-ballistics](crates/xrf-game-ballistics/README.md) |

`xrf-game import-xray-definitions <root>/definitions --root <root>` writes them from a tree's X-Ray configs, sounds and
spawn ([xrf-game-xray-definition-import](crates/xrf-game-xray-definition-import/README.md)). If one of the files exists it
writes nothing, unless `--force` is given. It loads the files as the game does and lists each issue; exit code 3 means
the game refuses them until they are mended. `--spawn <name>` chooses the spawn whose levels, objects and patrols are
read when the tree has several. The game reads no spawn. A tree without definitions starts no game, as nothing places
the player's actor; [`validate-configs`](#checking-configs) lists what is missing.

The import also turns every X-Ray model and motion bank under `meshes` into a glTF file under `models`, beside the
directory of the definitions. What is said of a model goes to `definitions/models`. The game draws these in place of the
X-Ray ones, which stay for what still reads them, such as item icons. The textures stay where they are. Call of
Pripyat's 877 models take a few seconds and 290 MB. A model that cannot be converted is noted, and nothing is written or
removed for it.

Models are written once, as they are edited from then on: where `models` or `definitions/models` has some, an import
says so and leaves them, also with `--force`. `--force --models` replaces them, with any edit made to them. The game
finds them only beside a directory named `definitions`, so an import to another writes none. `--no-models` writes none
at all, and the game draws the X-Ray ones. `xrf-cli model import-xray` converts single models, and copies their
textures.

Beside the definition of each level the import writes `levels/<level>.graph`: the graph that creatures walk while the
player is far, in a built form that is not edited by hand. A level changes or is added without a change to the graph of
any other.

The [reference](#reference) tells how any definition is written, and has a page for each kind: every field with its
values, bounds, unit and default, and a template to copy, with required fields empty and every other a comment at its
default.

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
| F                         | Take the item you look at within 2 m, or search an open box or a dead creature.                          |
| G                         | Drop the item in hand 0.5 m ahead. Never drops quest items or what its slot keeps, such as the knife.    |
| 1 to 6                    | Take the item of a slot in hand or put it away, by the `input_action` definitions `wpn_1` to `wpn_6`.    |
| Left / right mouse button | Fire / aim down the sights. With a grenade or bolt: throw at once / hold back for a farther throw.       |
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
| Ctrl+Shift+F10            | Turn [window input](#window-input) back on.                                                              |
| Escape                    | Close the topmost thing: drawer, tools mode, inventory or search, menu, free camera; else open the menu. |

- **Taking** picks the nearest free-standing item within 1 m of the view ray, unless a solid face is in the way.
  Passable faces such as bushes do not block it. The target is found at the tick that takes the press.
- **Searching** opens a window with your items beside the holder's, with take, put and take-all buttons. It closes when
  the holder is out of reach.
- **Quick slots** each name the entity of an item. Using one takes the first item of that entity with uses left, from
  slots that are not drawn, then from the pack. Console `inventory quick_slot <1-4> <entity|none>` sets a slot.
- **Mouse buttons** are named `mouse1` to `mouse5` (left, right, middle, back, forward) in bindings.
- **Your own bindings** override the tree's keys. Console `bind <action> <key>` sets one, and `second` after the key
  sets the action's second key. The settings file keeps only your overrides (`input.bindings`,
  `input.bindings_secondary`).
- **More actions** come from [`input_action` definitions](crates/xrf-game-state/README.md#input-actions), which a mod
  may add. `bind` completes them beside the game's own.

## HUD

The HUD shows on the actor's own view, never over the menu or a loading screen:

- **Bottom left:** health (marked while bleeding), stamina, satiety and radiation bars, with active effects, their
  stacks and seconds left above them.
- **Bottom centre:** the quick slots, each with its number, entity and how many you carry.
- **With a weapon drawn:** the crosshair from `[hud_cursor]`, widened by current dispersion and hidden while aiming.
  Bottom right shows loaded and carried rounds, the fire mode (`A` for automatic, else shots per pull) and the ammo's
  entity, or how many grenades are left. A bar under the others fills as a throw is held back.

Console `weapon` prints the drawn weapon's state between two ticks, with each value of its next shot, what makes it so
and any recoil. Its verbs (`weapon fire`, `weapon reload`) act like the matching keys.

## Console

Grave opens the console drawer, in release runs too. A line is either a command with arguments or a dotted setting path:
the path alone shows the value, and a path with a value sets it. The bridge's `game_console` tool runs the same lines.
[xrf-game-console](crates/xrf-game-console/README.md) describes the registry.

- `help` lists commands, each group once with its verbs. `help <command>` shows its syntax and accepted words,
  `help <group>` its verbs, `help <setting>` its value and accepted values. An unknown name suggests the nearest ones.
- A group is a noun with verbs (`time factor`, `saves delete`, `weather set`, `timings tick`). The noun alone either
  shows its state (`time`, `saves`, `alife`, `weather`, `music`, `inventory`, `weapon`) or lists its verbs (`settings`,
  `facts`, `logic`, `patrol`, `timings`, `camera`, `log`, `view`). A word that is not a verb is the noun's value.
- A refused word close to a verb gets a suggestion: `time faktor 3` answers `did you mean 'time factor'?`. Close means
  at most two edits, or one for verbs of four letters or fewer; swapping two neighbouring letters counts as one edit.
- Tab completes command and group names, then a group's verbs, setting names and argument words.
- A command that changes the game answers once a tick takes it, or with `Not taken: <reason>`. While paused it answers
  `Taken once the game steps again`. If the tick then refuses it, the line shows again with `Not taken: <reason>` and a
  warning is logged.
- A line with no answer within 20 s answers that the game did not respond.
- Every line is logged at debug level under `xrf_game::console::line`.

Common commands; `help` lists all of them:

| Command                                         | Effect                                                                            |
| ----------------------------------------------- | --------------------------------------------------------------------------------- |
| `start [seed]`, `stop`                          | Start a [new game](#a-new-game) (stopping the current one), or return to no game. |
| `rules difficulty [difficulty] [preset]`        | Show the running game's [difficulties](#difficulties), or choose a preset of one. |
| `travel <level>`                                | Move the actor to another level, as X-Ray's `jump_to_level` does.                 |
| `save [name]`, `load [name]`                    | Save the game, or load a save; without a name, a quick save or the last save.     |
| `saves`, `saves delete <name>`                  | List the saves, or delete one with its backup.                                    |
| `status`, `alife`, `hooks`                      | Show the game, A-Life or the script hooks.                                        |
| `find <text> [count]`                           | Find objects by name, entity, placement key, story id or id.                      |
| `inspect <object>`                              | Open the inspector on an object, by id, placement key or story id.                |
| `camera goto <object>`                          | Fly the [free camera](#free-camera) to an object, named as for `inspect`.         |
| `facts list [text]`                             | List the facts this game has set, or those whose name contains a text.            |
| `logic rules [text]`                            | List the world's rules: what wakes each, and whether it has run.                  |
| `logic trace [text]`                            | Show the latest runs of rules and state machines, with what each read and did.    |
| `logic rule <name>`                             | Show one rule: what keeps it from running, and how often it fired.                |
| `logic state_machines [text]`                   | List the state machines, such as quests, and the state each is in.                |
| `logic state_machine <name> [subject]`          | Show one state machine: its states, and what each transition still waits for.     |
| `logic events [text]`                           | List the events rules can wait for, with their roles and who emits each.          |
| `logic stats [text]`                            | Show how often rules and state machines were triggered, evaluated and fired.      |
| `facts test <condition>`                        | Show whether a condition holds, with the value of each part of it.                |
| `patrol list [count]`                           | List the level's patrols, nearest first.                                          |
| `action set_fact <fact> [value]`                | Set a fact of the world; without a value, a boolean becomes true.                 |
| `action emit_event <event> [role=id]..`         | Wake what waits for an event, as if it had happened.                              |
| `action give_loadout <id> <loadout> [on]`       | Give a loadout beside what is held; `on` gives it in place of that.               |
| `action start_state_machine <name> [id]`        | Start a state machine, for an object if it runs for a subject.                    |
| `action launch <id> <x> <y> <z> [local]`        | Throw an online creature off its feet, in m/s; `local` is right, up and ahead.    |
| `action knock_down <id> <x> <y> <z> [local]`    | Knock a creature or the player down, in m/s; it gets up again.                    |
| `action stagger <id>`                           | Have a creature stagger as if hits wore it down.                                  |
| `action set_health <id> <health>`               | Set a creature's health, 1 being full; one left with none dies.                   |
| `action set_attribute <id> <attribute> <value>` | Set a stored attribute of a creature, such as satiety.                            |
| `action give_item <id> <item>`                  | Create an item in a creature's inventory.                                         |
| `action spawn <creature> [<x> <y> <z>]`         | Create a creature at a place; by default 4 m ahead of the player.                 |
| `action walk_patrol <id> <patrol> [stop]`       | Walk a creature or squad along a patrol; `stop` ends at a dead end.               |
| `action attack <id> <target>`                   | Have a creature attack another; `actor` is the player.                            |
| `action hit <id> <damage type> [power] ..`      | Hit a creature without a weapon; armour and immunities weaken it as any hit.      |
| `action explode <entity> <x> <y> <z>`           | Set off an entity's explosion at a place: its blast and its fragments.            |
| `action throw <entity> [speed]`                 | Throw a grenade or another projectile along the player's view, at 20 m/s.         |
| `action apply_effect <id> <effect>`             | Put an effect on a creature; `remove_effect` and `clear_effects` end them.        |
| `action enter_state <name> [state] [id]`        | Put a state machine in a state on the next tick; its initial one by default.      |
| `alife events [count]`                          | Show recent A-Life switches.                                                      |
| `damage events [count] [creature]`              | Show the latest hits, with the power after everything that weakened them.         |
| `damage table [creature] [bone] [power] ..`     | Show what a hit of each damage type would do to a creature, and hit nobody.       |
| `effects status`                                | Count the effects on creatures, and the creatures under each.                     |
| `effects events [count] [creature]`             | Show the latest changes of effects, each with its cause.                          |
| `log level [target] [level\|default]`           | Show or set the log level for all targets or a prefix.                            |
| `settings list [part]`, `settings save`         | List the settings, or save those changed.                                         |
| `hud [part] [on\|off]`                          | Show or hide the HUD or a part. See [Hiding the HUD](#hiding-the-hud).            |
| `time [hh:mm]`, `time factor [factor]`          | Show or move the time of day, or its game seconds a second.                       |

## Developer tools

F10 toggles tools mode, which shows a menu bar across the top. In a release run it answers that tools mode is a
development command. While tools mode, the console drawer or the menu is open, the tools hold the keyboard and mouse. A
frame readout (top left) and a camera readout (bottom right) are always shown. The tools are drawn by
[xrf-game-devtools](crates/xrf-game-devtools/README.md).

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
| `inspector` | One object; for a creature, also its hits, effects, worn items, attributes and memory; for a weapon, its attacks.        |
| `audio`     | Audio settings (volumes, background share), listener, voices, music track choice, ambient channels, mixer and acoustics. |
| `items`     | Every item by category with its picture, a filter, and a button that gives up to 100 to the player.                      |
| `paths`     | Creatures sent somewhere: their progress, who sends each, and who is in its way. Click a row to inspect it.              |
| `falls`     | Creatures knocked down, dead or worn by hits: the state of each and how near it is to staggering.                        |
| `cache`     | Whether caching is on, the directory, its size and last prune, and what each store read, derived, wrote and holds.       |
| `about`     | The running instance: build, machine, launch, game, changed settings, cache, files, environment. Copy all copies it.     |

In tools mode, a left click on the view selects the object under the cursor in the inspector.

### The menu

`menu [on|off]` opens a menu over the game and pauses it. Over a running game it offers Resume, New game, Load last
save, Saves, Stop game and Quit; with no game, Start, Load last save, Saves and Quit. With no game the menu is always
shown; while a level loads, it is hidden and `menu` is refused.

Under the buttons is each [difficulty](#difficulties) of the tree, with its presets and the values of the chosen one.
With no game, a click picks the preset of the next new game, until the run ends. Over a game it changes that game once
the menu closes, unless another is loaded or started first. New game starts at the presets shown.

Each button runs a console line, shown as its hint, and whole while the pointer is on it. A game that fails to open
returns to the menu and shows the error. Tools mode hides the menu window; the drawer and F10 still work over it.

## Window input

`--window-input` or console `window_input [on|off]` sets whether the window's keyboard, mouse and gamepads play. Agents
turn it off for tests and captures, so input reaching the focused window cannot move the player. With it off:

- every held key and button is released, and the cursor is freed;
- a notice in the top right says how to get input back;
- only closing the window and the chord **Ctrl+Shift+F10** reach the game. The chord turns window input back on, and
  bridge input cannot press it.

The status read reports the state as `windowInput`.

## Hiding the HUD

Console `hud [part] [on|off]` hides HUD parts for a clear view or a capture. It works in release runs too.

| Part         | Covers                                                |
| ------------ | ----------------------------------------------------- |
| `indicators` | Condition bars and effects, quick slots, ammo readout |
| `crosshair`  | The crosshair                                         |
| `weapon`     | First-person hands and the weapon in them             |

`hud` alone lists the parts, `hud weapon` toggles one, and `hud off` or `hud on` sets all. The inventory and search
windows are not affected. The choice persists across levels and games and is forgotten on exit. The status read and
capture metadata list hidden parts as `hudHidden`.

## Hidden window

On macOS a window that is covered, minimised or on another Space is hidden, and by default the game draws nothing into
it. A load then ends once the level is ready instead of on its first settled frame. A window capture waits for the
window to show and fails after 10 s; a `clean` capture is refused.

With `--draw-hidden` the game draws a hidden window's frames into an image of the window's size at the background frame
rate, so loads settle and captures work as usual. App Nap does not slow it. The MCP bridge starts the game this way, and
the status read reports it as `drawHidden`.

On Windows only a minimised window is hidden. It has no client area, so it draws nothing either way.

## No window

`--offscreen` opens no window and needs no display, so checks run on a machine with nobody logged in. A GPU is still
required. The game draws into an image at the resolution its settings select, at the background frame rate. The menu,
loads, captures, recordings and the control endpoint work as usual. Window input starts off and full screen is ignored.
The status read reports it as `offscreen`.

## Free camera

`camera free [on|off]` starts a free flight from the current view, or ends it. Escape also ends it. While flying:

- the movement keys fly the camera, starting at noclip speed; the mouse wheel doubles or halves the speed between 0.5
  and 160 m/s;
- the actor stands still, and the view, sound listener, streaming and inspector all follow the camera;
- A-Life still switches objects around the actor, so objects far from the actor are not drawn however far you fly;
- a cyan post and ring mark where the actor stands.

`camera goto <object>` places the free camera 4 m from an object and 2 m up, looking at it. The object is named by its
id, by its placement key such as `zaton.zat_b7_door`, or by its story id.
`camera pose <x> <y> <z> [<tx> <ty> <tz>] [free] [fade]` moves the actor as a recorded command, or with `free` moves the
free camera at once.

The camera verbs are development commands. The free camera works while paused and during a replay.

### Camera jumps

A change of the camera's pose within 10 m is a snap: motion vectors and the sound listener's speed ignore it. A farther
change, a level change, a load, or leaving or placing the free camera is a cut, which also resets the renderer's
histories. Starting the free camera is neither. Each drawn object also reports its own teleports, including those in
ticks that no frame drew.

The actor's view has a head bob while moving and a short camera animation when a move starts, from the tree's
`[bobbing_effector]` and `anims\camera_effects\actor_move`.

## Pausing and stepping

- `pause [on|off]` holds or releases the developer pause. With no argument it toggles.
- `step [ticks]` runs that many ticks (default 1, at most 360,000), then pauses. A pause during a step stops it.
- The Pause key, the Time menu and the weather panel run these lines. The menu holds its own pause, so closing it does
  not undo yours.

While paused, A-Life, physics and game time stop; drawing, panels, the console and sound keep running. Movement, use,
inventory and weapon keys do nothing. Held keys, the trigger and the sights are released until pressed again. A click in
an open window is taken at the next tick. Losing window focus never pauses. Pauses and steps are not recorded. The
readout shows `Tick 4210 · paused` or `Tick 4203 · stepping to 4210`.

## Drawing and debug views

`draw [kind] [on|off]` draws A-Life and level data into the view, without labels. All kinds start off and are never
saved:

| Kind          | Draws                                                                                                      |
| ------------- | ---------------------------------------------------------------------------------------------------------- |
| `squads`      | Squads (magenta with a member online, purple without), with a line to their smart.                         |
| `smarts`      | Smart terrains as blue 15 m posts.                                                                         |
| `switch`      | The A-Life online and offline distances around the actor (green and red rings).                            |
| `graph`       | Game graph vertices and edges.                                                                             |
| `volumes`     | Volumes within 150 m of the view, such as smart terrains and quest zones: light blue, lime while occupied. |
| `ladders`     | Ladder boxes in yellow, with their climbing side and points in white.                                      |
| `paths`       | Ways of creatures sent somewhere: teal, orange making way, red blocked or failed.                          |
| `falls`       | Fallen bodies: red falling, orange lying, white rising, grey dead; violet staggers. Falling items: red.    |
| `projectiles` | Projectiles with a line of their next quarter second: red burning, yellow flying, grey lying.              |
| `navigation`  | Walkable ground near the player: a colour a floor, red out of reach; thick walls, drops, connections.      |

The status read lists the drawn kinds as `drawn`.

`view debug [view|off]` shows a renderer debug view instead of the normal picture: albedo, normals, light, shadow
cascades, overdraw and more. `view debug` alone lists them. The status read reports `debugView`.

## Screenshots

Console `screenshot [clean|tools]`, F12, the General menu and the bridge's `game_capture` take a screenshot.

- `clean` (the default) is the world alone, without panels or overlays. A debug view is kept, as it is the picture.
- `tools` is the window as shown, panels included. F12 takes `tools` in tools mode and `clean` otherwise.
- Screenshots save as `appdata/screenshots/ss_<date>_<time>_<level>.png` in local time; bridge captures go to
  `appdata/captures/`. Existing files are never overwritten.
- Each PNG carries the game state (`GameScreenshotMetadata`) as JSON in an `iTXt` chunk named `xrf-game`.
- Files are written on a separate thread. At most eight shots can queue.

Screenshots work while paused, from a free camera and during a replay. They are never recorded.

## Saves

F5 and F9, console `save [name]` and `load [name]`, and the menu's Load last save button save and load the game. The
menu's Saves window lists every save with its thumbnail, level, time of day and age, scrolling past five entries. It
loads or deletes a save after asking, and saves the current game under a typed name.

**Names and files**

- A name is the rest of the line, spaces included, up to 64 characters, compared without case. It is stored in the
  save's header.
- The file is `appdata/saves/<slot>.xrfgs`. The slot is the name reduced to characters every host accepts
  (`Before the Bridge` becomes `before_the_bridge`). Saving under an existing name replaces that save.
- The previous write is kept as `<slot>.xrfgs.bak`, which a load reads when the save is damaged.
- Without a name, a save overwrites the oldest of `Quick save 1` to `Quick save 3` (slots `quicksave_1` and on), and a
  load takes the most recent save of any kind, as X-Ray's `load_last_save` does.

**Saving and loading**

- A save copies the state between two ticks and writes it on a separate thread, so the game pauses only for the copy.
  The next drawn frame becomes the thumbnail.
- A load on the played level replaces the state between two ticks, and the game continues from the save's tick. Any
  other save opens as a new game on the level it was made on. A save of a level that the world does not have is refused,
  and the game plays on.
- A save written by this build with the same game data must reproduce its recorded digest, or the load is refused. A
  save from another build, level or game data loads with one warning per difference; entries naming game data that no
  longer exists are dropped and listed.
- Saves work while paused.
- A recording stores each load with the state it installed, and the replay loads it at the same tick. A replay loads no
  other save until it ends.

## Weather, music and grass

None of these affect the game state; they are never recorded or saved.

- **Weather:** the game plays the level's first weather cycle. `weather`, `weather list`, `weather set` and `weather fx`
  show and change it.
- **Music:** level music follows the world schedule. `music`, `music list` and `music set <track>|auto` show and steer
  it, also during a replay.
- **Grass** bends around the camera, walking creatures and your shots. `view.grass.bending.*` sets how it bends and
  `world.grass.*` sets what bends it.

## Recording and replay

A recording reproduces a session exactly, for debugging. It covers one game and ends when that game stops.

```powershell
cargo make run-game start 7 --root <tree> --record session.jsonl
cargo make run-game load quicksave_1.xrfgs --root <tree> --record session.jsonl
cargo make run-game replay session.jsonl --root <tree>
cargo make run-game verify session.jsonl --root <tree>
```

It replays only on the machine and build that made it, since math functions such as `sin` and `exp` differ between
platforms. The format stays at version 1, with no compatibility promise until the first release.

**Recording.** `--record` writes one JSON value per line, in this order. A crash loses at most one second.

1. A header: format version, the whole [new game](#a-new-game) (seed, rules such as the presets of difficulties, actor,
   loadout and facts), the level of the save it opened from, when started with `load`, the fingerprint of the world's
   graph, mode, tick rate, and the state's fields such as `world.stores.intents`.
2. The full save the game opened from, when started with `load`.
3. Each command with its tick, a state digest every 100 ticks with a 32-bit value per field, and each load (F9, `load`,
   the Saves window) with the full save it installed. Ticks continue from a loaded save's.
4. The end tick.

**Replaying.**

- `replay` plays the recorded commands with live input ignored and compares every digest. The log reports
  `The replay followed its recording to its end at tick N: all M state digests matched`, or the tick of the first
  mismatch and the fields that differ there. Live input resumes after the end.
- A header naming no rules is refused at its line, and a recording cut off before the save it starts from is refused.
- With `--paused`, the replay starts held and you step it with `step`.
- `replay <old> --record <new>` records a replay again with this build's digests. Use it after a change that moves the
  digests on purpose.
- `verify <file>` replays with no window, renderer, audio, settings or control endpoint, back to back to the recording's
  end. It exits with the same codes as `replay --exit-at-end`.

**Testing saves.** With `--save-every <ticks>`, the state is written as a full save file in memory every that many
ticks, read back, and loaded in place. The digests after each load show whether the loaded game continues exactly.

- A load must be lossless: the reader skips, defaults and drops nothing, and the loaded state has the saved digest.
- A lossy load stops the game with exit code 1, names the differing fields, and keeps the save beside the recording as
  `<recording>.tick-<n>.xrfgs`.
- The recording's own loads restart the tick count.
- A replay that never reaches a multiple of the period is refused.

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

The game keeps its files in `appdata/` beside the executable when that directory is writable, as X-Ray does, else in the
user's local data directory (`com.xrf.game`). The editor shares `appdata/`.

| Path                            | Contents                                                                                      |
| ------------------------------- | --------------------------------------------------------------------------------------------- |
| `settings.ltx`                  | Settings unlike the preset's. Saved on quit and by `settings save`.                           |
| `saves/`                        | [Saves](#saves) and their backups.                                                            |
| `logs/`                         | `xrf-game.<UTC start>.<process>.log`, shared with the editor.                                 |
| `screenshots/`, `captures/`     | Screenshots and bridge captures.                                                              |
| `crashes/<UTC time>.<process>/` | Reports of crashes, and of freezes (`.freeze`) and lost GPUs (`.gpu`). 10 of each are kept.   |
| `cache/game/`                   | Data derived from the tree, such as levels' collision, and the renderer's. Pruned once a day. |

`--no-cache` or the `cache.is_enabled` setting turns the caches off.

A panic, a native crash of a game's run, or an error that ends a run in a window saves a crash report: `report.txt` (the
error, everything the `about` panel shows as it last stood, and a panic's backtrace) plus copies of the log and
`settings.ltx`. A panic or a native crash adds `crash.dmp`, a minidump with every thread's stack. After an attended run
ends this way, an error dialog names the report's directory.

A game's run starts a second `xrf-game` process, its crash monitor. It saves the report and dump, shows the dialog once
the run is gone, and then ends. A run whose monitor does not answer saves the report and shows the dialog itself,
without a dump. The development command `crash <kind>` crashes the game on purpose to check this.

A game that freezes gets a report and a dump too, at most three a run. It is frozen once its main, render or game loop
thread has worked on one turn for 30 s, not counting time in which the whole process stood still. The report names the
stuck threads, and later tells how the freeze ended. The game is never ended for it, and no dialog shows. The
development command `freeze <seconds>` stops the main thread on purpose to check this.

A game whose GPU is lost, as after a hang or a driver update, starts its renderer again and goes on. It saves a report
without a dump, at most three a run: the reason that the graphics API gives, the GPU with its driver, the GPU memory in
use shortly before, and when the renderer could draw again or why it cannot. A GPU lost again within about a minute has
the renderer wait before it starts, 2 s at first and up to 64 s. The development command `lose_gpu` drops the GPU on
purpose to check this.

The backtrace of a packaged game holds addresses instead of function names. To read them, see
[Crashes of a packaged game](../../DEVELOPMENT.md#crashes-of-a-packaged-game).

Logs go through [xrf-logging](../../crates/xrf-logging/README.md). `log level` starts from `RUST_LOG` and filters both
the file and the drawer.

## Profiling

The `tracy` feature turns every profiling scope into a Tracy zone through
[xrf-profiler](../../crates/xrf-profiler/README.md). `tracy-memory` adds allocations with call stacks, for memory work,
not timing. Both use the `tracy` profile (release with line tables, in `target/tracy`):

```powershell
cargo make build-game-tracy
cargo make run-game-tracy start --root <tree>
cargo make run-game-tracy-memory start --root <tree>
```

Connect Tracy 0.14, then run. Scopes are coarse: per tick and system on the loop thread (`loop tick`, `movement`,
`alife`, ...), per stage on the main thread (`main iteration`, `main draw`, ...), and per stage while loading
(`load level`, `load physics`, ...). Without the feature, the scopes compile to nothing.

Without Tracy, console `timings tick` and `timings main`, the graphics panel and the status read show the latest, mean
and worst cost of each tick, system and main-thread stage over the last second.

## How it fits together

Two threads do the work:

- **The game loop** steps the game state 100 times a second ([xrf-game-loop](crates/xrf-game-loop/README.md)). Only a
  `GameCommand` sent through `GameLoop::send` changes the game: a creature's `Control`, which the player's keys and
  windows send for the player alone (`GameSimulation::send_player`), or a `World` change such as a pose, game time or a
  level. Each tick publishes a frame (camera, poses, input, the weapon in hand) and events (sounds, shots, A-Life
  switches, changes of effects). The HUD and the player's windows subscribe to models that the loop rebuilds only when
  their content changes (`GameLoop::subscribe`).
- **The main thread** reads those frames, draws, plays sound and handles input through a stack of layers, topmost first:
  the control endpoint (with `--mcp` or `--listen`), the developer tools, then the player. It sleeps until input arrives
  or something is due.

Everything else is presentation: weather, music, panels, drawing, the free camera, pause, screenshots and window input.
It sends the loop nothing and is never recorded, so it works while paused and during a replay.

Data lives for one of three spans:

- **The run:** the window, the renderer and the mounted tree with its configs, materials and audio.
- **The game:** the seed, game time, object registry, A-Life, the player and the script hooks. `stop` drops it.
- **The level:** the physics world, obstacles, navigation mesh, and the level view. `travel` replaces it.

### Crate tiers

The game's crates live in `crates/`. Each declares its tier as `tier` under `[package.metadata.xrf]` in its manifest.
`src/tests/game_crate_tiers/` fails when a crate:

- declares no tier;
- depends on a tier its own may not name;
- is in one of the six simulation tiers, foundation to server, and reaches a windowed crate (renderer, audio, the
  window, egui) through normal dependencies;
- is below the tools tier and depends on the bridge's wire;
- is below the server tier and depends on a crate that opens a tree (`xrf-vfs`, `xrf-ltx-project`, `xrf-level-source`,
  `xrf-session`).

| Tier         | May name                                                   |
| ------------ | ---------------------------------------------------------- |
| Foundation   | Foundation                                                 |
| Vocabulary   | Foundation, never another vocabulary crate                 |
| System       | Foundation and vocabulary, never another system            |
| Behaviour    | Foundation, vocabulary and system, never another behaviour |
| Composition  | The four tiers above                                       |
| Server       | The five tiers above and server                            |
| Presentation | The six tiers above and presentation                       |
| Tools        | Every tier but the root                                    |
| Root         | Every tier                                                 |

**Foundation**

- [xrf-game-loop](crates/xrf-game-loop/README.md): the fixed-rate loop, pausing, recording, frames for presentation.
- [xrf-game-objects](crates/xrf-game-objects/README.md): the object registry and ids.
- [xrf-game-serialization](crates/xrf-game-serialization/README.md): the save and digest encoding of the state.
- [xrf-game-serialization-derive](crates/xrf-game-serialization-derive/README.md): derive for saved state.
- [xrf-game-world](crates/xrf-game-world/README.md): the world state: per-object stores and random streams.
- [xrf-game-config](crates/xrf-game-config/README.md): typed config reading with logged issues.
- [xrf-game-definition](crates/xrf-game-definition/README.md): definitions, declared in Rust and read from LTX layers.
- [xrf-game-definition-derive](crates/xrf-game-definition-derive/README.md): derives for definition kinds and choices.
- [xrf-game-expression](crates/xrf-game-expression/README.md): conditions over facts, written as text, and values picked
  by them.
- [xrf-game-hooks](crates/xrf-game-hooks/README.md): typed hooks that scripts can replace.
- [xrf-game-graph](crates/xrf-game-graph/README.md): the world graph and patrol paths.
- [xrf-game-save](crates/xrf-game-save/README.md): save files and the save directory.
- [xrf-game-command](crates/xrf-game-command/README.md): the command model: signature, values, help, schema and answer.
- [xrf-game-command-derive](crates/xrf-game-command-derive/README.md): derives for a command's arguments and answer.
- [xrf-game-console](crates/xrf-game-console/README.md): the console command registry.

**Vocabulary**

- [xrf-game-contract](crates/xrf-game-contract/README.md): messages between systems: intents, shots, hits, sound cues.
- [xrf-game-attributes](crates/xrf-game-attributes/README.md): creature attributes with modifiers.
- [xrf-game-facts](crates/xrf-game-facts/README.md): the world's facts, declared in definitions and changed in play.

**System**

- [xrf-game-alife](crates/xrf-game-alife/README.md): online and offline switching, the offline schedule.
- [xrf-game-simulation](crates/xrf-game-simulation/README.md): start squads, smart terrains, character picks.
- [xrf-game-movement](crates/xrf-game-movement/README.md): walking, flying, jumping, leaning, ladders, knockback and
  knockdown.
- [xrf-game-navigation](crates/xrf-game-navigation/README.md): patrols, formations, paths, and creatures making way.
- [xrf-game-collision](crates/xrf-game-collision/README.md): props and creatures as physics obstacles.
- [xrf-game-animation](crates/xrf-game-animation/README.md): the motion each creature plays.
- [xrf-game-body](crates/xrf-game-body/README.md): creature hit boxes posed for hit tests, and ragdolls.
- [xrf-game-weapons](crates/xrf-game-weapons/README.md): weapons in hand: firearms, launchers, grenades and bolts.
- [xrf-game-ballistics](crates/xrf-game-ballistics/README.md): bullets and projectiles in flight, and explosions.
- [xrf-game-health](crates/xrf-game-health/README.md): damage, armour, wounds and death.
- [xrf-game-effects](crates/xrf-game-effects/README.md): timed effects from items such as food and medkits.
- [xrf-game-vitals](crates/xrf-game-vitals/README.md): stamina, hunger and alcohol.
- [xrf-game-inventory](crates/xrf-game-inventory/README.md): inventories, searching, item use, quick slots, supplies.
- [xrf-game-death](crates/xrf-game-death/README.md): death loot and corpse release.
- [xrf-game-sound](crates/xrf-game-sound/README.md): footstep, jump and landing sounds.
- [xrf-game-volumes](crates/xrf-game-volumes/README.md): who is inside each zone of a level.
- [xrf-game-lighting](crates/xrf-game-lighting/README.md): the lights of placed objects, such as lamps.
- [xrf-game-script](crates/xrf-game-script/README.md): script functions and data, rules and state machines.

**Behaviour**

- [xrf-game-behaviour](crates/xrf-game-behaviour/README.md): what creatures remember and decide: attacks, monsters'
  strikes and leaps, and staggering from hits.

**Composition**

- [xrf-game-state](crates/xrf-game-state/README.md): the simulation composed: state, phases, a new game's start, its
  saved form.

**Server**

- [xrf-game-server](crates/xrf-game-server/README.md): the mounted tree, games opened, recorded, replayed and saved,
  reads of the running game, and the histories of its events.
- [xrf-game-xray-world-import](crates/xrf-game-xray-world-import/README.md): the world a new game starts from, read from
  X-Ray's files.

**Presentation**

- [xrf-game-settings](crates/xrf-game-settings/README.md): presets, the settings file and the settings store.
- [xrf-game-platform](crates/xrf-game-platform/README.md): the window and input over SDL 3.
- [xrf-game-overlay](crates/xrf-game-overlay/README.md): the single egui host for every screen.
- [xrf-game-ui](crates/xrf-game-ui/README.md): the player's screens: HUD, inventory, search, menu.
- [xrf-game-presentation](crates/xrf-game-presentation/README.md): the play cycle and its layers. It reaches the tools
  only through the `GameOverlayTools` hooks, which `()` implements for a game without tools.

**Tools**

- [xrf-game-xray-definition-import](crates/xrf-game-xray-definition-import/README.md): definition files written from
  X-Ray configs.
- [xrf-game-devtools](crates/xrf-game-devtools/README.md): readouts, the console drawer, the menu bar and panels.
- [xrf-game-endpoint](crates/xrf-game-endpoint/README.md): the game side of the agent control endpoint.
- [xrf-game-tools](crates/xrf-game-tools/README.md): the developer tools the game is assembled with, and their reads.

**Root** is this crate. `src/run/` has a file for each run, and `src/process/` takes the process from its command line
to its exit code. `src/tests/game_module_direction.rs` fails if a root file outside `src/run/` and `main` names a tools
crate.

## Control endpoint

With `--mcp` or `--listen`, the game takes requests from the [xrf-game-mcp](../xrf-game-mcp/README.md) bridge through
[xrf-game-endpoint](crates/xrf-game-endpoint/README.md). Without them it reads no input and opens no port.

| Request    | Does                                                                                                                               |
| ---------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| `input`    | Plays keys and mouse as if from the window; answers after the last step runs.                                                      |
| `command`  | Runs an exposed command with values, as `game_pose` runs `camera pose`.                                                            |
| `describe` | Answers the game's description with the run's level (`development`).                                                               |
| `wait`     | Waits for a tick, game time, a log line or a flow stage (`menu`, `loading`, `playing`).                                            |
| `capture`  | Takes a screenshot and answers its path, size and metadata.                                                                        |
| `console`  | Runs a console line.                                                                                                               |
| `read`     | Answers a developer panel's reading as JSON: status, A-Life, events, find, object, paths, falls, effects, frame, weather or sound. |
| `quit`     | Quits.                                                                                                                             |

- `command` refuses a name that the description exposes no call for, and values that the command's signature refuses, in
  the console's words. `camera pose` moves the actor, answers at the tick that takes it, and is refused during a replay;
  with `free` it moves the free camera and answers at once.
- The description is the one `help --json` prints. Its digest and the run's level go into `ready` and `attach.json`, and
  the bridge lists only the tools that level offers.
- Each read is declared once in [xrf-game-tools](crates/xrf-game-tools/README.md) with its arguments, which the
  description lists and the game validates calls against.
- When a bridge disconnects, the game releases every key it held and drops its unanswered requests.
- A console line, read or capture waits at most 35 s, longer than the bridge's own 30 s timeout.

Every read follows these rules, enforced by tests:

- every field is present, an unknown value is `null`, and a list is always a list;
- a missing value can have a reason in a field beside it named with `Absent` (`reportAbsent`), `null` when the value is
  there;
- every number names its unit (`positionM`, `headingDeg`, `worstUs`, `widthPx`) unless it is a count, id, tick or ratio.

## Checks

From the repository root:

```sh
cargo test --locked -p xrf-game        # the binary
cargo test --locked -p xrf-game-state  # the simulation and its digest pins
cargo make check-game                  # tests and Clippy for every game crate
```

Opening, drawing and closing a level are checked by running the game on a tree.
