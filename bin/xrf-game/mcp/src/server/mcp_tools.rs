use serde_json::{Map, Value, json};

use crate::bridge::game_bridge::GameBridge;
use crate::bridge::game_failure::GameFailure;
use crate::bridge::game_launch::GameLaunch;
use crate::bridge::log::game_log_mark::GameLogMark;
use crate::bridge::log::game_log_query::GameLogQuery;
use crate::wire::game_input::GameInput;
use crate::wire::game_read_subject::GameReadSubject;
use crate::wire::game_request_kind::GameRequestKind;
use crate::wire::game_wait_request::GameWaitRequest;
use crate::wire::game_wait_until::GameWaitUntil;

/// Bridge tools: names, agent descriptions, argument schemas and bridge calls.
pub(crate) struct McpTools;

impl McpTools {
  /// Lists every tool for `tools/list`.
  pub(crate) fn list() -> Value {
    let point = |what: &str| {
      json!({
        "type": "array",
        "items": {
          "type": "number",
          "minimum": -GameRequestKind::MOST_COORDINATE,
          "maximum": GameRequestKind::MOST_COORDINATE
        },
        "minItems": 3,
        "maxItems": 3,
        "description": what
      })
    };
    let place = |what: &str| {
      json!({
        "type": "number",
        "minimum": -GameInput::MOST_PLACE,
        "maximum": GameInput::MOST_PLACE,
        "description": what
      })
    };
    let mark = || {
      json!({
        "type": "string",
        "maxLength": GameLogMark::LONGEST,
        "description": "A mark an earlier game_log or game_errors answered"
      })
    };
    // One step alone runs within the bound all of a request's steps share.
    let longest_ms: u64 = u64::try_from(GameInput::LONGEST.as_millis()).unwrap_or(u64::MAX);

    json!([
      {
        "name": "game_start",
        "description": "Start the native game on an X-Ray game tree and wait until it stands ready, up to 300 s: \
          with `spawn` a new game starts from that spawn at once and is ready once its level shows; without it the game \
          opens on its menu, and game_console `start <spawn>` starts one later. A first run compiles shaders for a \
          while, and a game not ready by then is stopped. One game at a time. Unset, each option is the game's \
          default: the camera \
          flies (`mode` `fly`), a new seed is made from the clock and logged, the game runs, the settings file's \
          preset and values hold, and the window's keyboard and mouse play. Pass `window_input` `off` when testing, \
          checking, measuring or capturing: input reaching the focused window has moved the player in earlier runs, \
          and off only this bridge's input plays. Leave it on when the user asked for help in a game they play or \
          will test after your setup, or hand it back once the scene is set with game_console `window_input on`. A \
          person at the machine can take the input back with Ctrl+Shift+F10, after which the pose may move; \
          game_read `status` tells whether it plays (`windowInput`). \
          Contradictions (`replay` with `record`, or with `spawn`, `mode` or `seed`, which a replay takes from its \
          recording; `seed`, `record` or `paused` with neither `spawn` nor `replay`) and values past their bounds are \
          refused before a game starts.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "root": {
              "type": "string",
              "minLength": 1,
              "maxLength": GameLaunch::LONGEST_PATH,
              "description": "The game tree's root folder: an installation, volumes or gamedata"
            },
            "spawn": {
              "type": "string",
              "minLength": 1,
              "maxLength": GameLaunch::LONGEST_NAME,
              "description": "The spawn a new game starts from at once, by name under the tree's `spawns`, as `all`; \
                its actor's level is the level shown"
            },
            "mode": {
              "type": "string",
              "enum": ["fly", "walk"],
              "description": "How the player moves: `walk` on foot over the level's collision (the default) or `fly`"
            },
            "seed": {
              "type": "integer",
              "minimum": 0,
              "maximum": GameLaunch::MOST_SEED,
              "description": "The new game's seed, the same seed starting the same game; from the clock unless given"
            },
            "replay": {
              "type": "string",
              "minLength": 1,
              "maxLength": GameLaunch::LONGEST_PATH,
              "description": "A recording to step again on this tree, its spawn, seed and mode its own"
            },
            "record": {
              "type": "string",
              "minLength": 1,
              "maxLength": GameLaunch::LONGEST_PATH,
              "description": "A file to record the session to, made anew"
            },
            "paused": {
              "type": "boolean",
              "description": "Start held at the first tick, drawing on, until `pause off` or `step`; false unless given"
            },
            "preset": {
              "type": "string",
              "minLength": 1,
              "maxLength": GameLaunch::LONGEST_NAME,
              "description": "A preset of the game's own in place of the settings file's, as `high`"
            },
            "set": {
              "type": "array",
              "maxItems": GameLaunch::MOST_SETS,
              "items": { "type": "string", "maxLength": GameLaunch::LONGEST_SET },
              "description": "Settings for this run, each `path=value`, as `window.mode=windowed`; never written back"
            },
            "window_input": {
              "type": "string",
              "enum": ["on", "off"],
              "description": "Whether the window's keyboard and mouse play: `on` unless given; `off` for tests, \
                checks, measurements and captures"
            }
          },
          "required": ["root"],
          "additionalProperties": false
        }
      },
      {
        "name": "game_attach",
        "description": "Attach to a game the user started by hand with `--listen`, instead of starting one, and \
          drive it with every other tool. Reads how from the game's attach.json; one game at a time.",
        "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
      },
      {
        "name": "game_detach",
        "description": "Stop driving the game attached to, leaving it running: the game drops what this bridge asked \
          and has not been answered, and lets go of every key and button this bridge's input holds down. A game \
          started by game_start is quit instead. The bridge's own input ending does the same.",
        "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
      },
      {
        "name": "game_read",
        "description": "Read, as JSON, what a developer panel shows: `status` (`flow`: `menu` with no game, `loading` \
          or `playing`, `menuOpen`: whether the menu shows, over a game it holds paused (`menu`); with no game loop \
          only these and `windowInput`; then level, tick, time of day and factor, the actor's camera, `view` \
          (`actor` or `free`) and `freeCamera` while one flies, A-Life's counts, whether a replay plays, \
          `windowInput` `on` or `off`, `drawn`: what `draw` draws into the view, `debugView`: the picture \
          `debug_view` shows, `off` for the normal one, `simState`: `kind` `running`, `paused` or `stepping`, \
          `pauseReasons` the names of the reasons that pause it (`developer`, `menu`), `untilTick` the tick a step \
          holds still at, `seed`, `weatherCycle`, `gameElapsedMs` (as of the latest frame), `tools`: `isOn` (tools mode), `panels` \
          open, `inspectedId` the object the open inspector shows, `isDrawerOpen`, `recording`: `recordPath` and \
          `replayPath`, `movement`: the player's as of the loop's latest frame, `mode` `walk` or `fly`, `isNoclip`, \
          `stance` (`standing`, `crouching`, `crouchingLow`) and `gait` (`walk`, `run`, `sprint`, `crouch`) and \
          `isOnGround` while walking (null in flight), `speedMPerS` the feet's distance between the last two frames \
          over the ticks between them (null with `speedAbsent` where it cannot be told), `held` the movement actions \
          the loop holds; null with `movementAbsent` before the first frame, `memory`: the readout's bytes, the \
          process's own commit and private working set, the GPU's memory used against its budget, and the bytes and \
          count of the resources the renderer holds allocated (`rendererAllocations`), `loop`: what the \
          loop's ticks cost, `spans` (`tick` with its sleep left out, `step`, each system in it, `frame`) each with \
          its `lastUs`, and its `meanUs` and `worstUs` over the last `windowTicks` (a second), the `lateness` of a \
          tick's start after its due time, and `lateTicks` begun more than `tickLengthUs` late), `main`: what the main \
          thread's work costs, `spans` (`iteration` with its wait for events left out, then its `events`, `flow`, \
          `console`, `layers update`, `draw`) and `builds` (the developer layer's `build`, its `game side`, `egui \
          run`, `tessellation`) each with `lastUs`, `meanUs`, `worstUs` over the last second, and `wakeupsPerS` and \
          `buildsPerS`), `alife` (status, last update, the online objects and squads nearest the player), `events` \
          (A-Life's events the game keeps, the last 5000 at most, as the A-Life panel's Events and `alife_events` show \
          them: those told after `after_tick` (all unless given), the newest first, each with its `tick`, `objectId`, \
          `kind` (`switched`, with `direction` `online` or `offline`); `dropped` how many the history let go since the \
          game began, `oldestTick` and `newestTick` of all it keeps (null while empty), `moreMatched` past `rows`; \
          poll with `after_tick` the last `newestTick`), `object` (one record by id, as `inspect` takes it), `find` \
          (the objects whose name, section, class or story id holds `text`, ignoring case, or whose id it is, on any \
          level, online or not: those on the actor's level nearest it first with `distanceM`, then the rest in id \
          order, `moreMatched` past `rows`), `frame` (the frame times summed, the frame report's sections), `weather` \
          (cycle, effect, offered lists, the view's report and its mix) or `sound` (heard or why not, listener, voices \
          loudest first, music, mixer, acoustics). Positions in engine space. Every number names its unit or is a \
          count or an id. A value not known is `null` and present, a list is always present, and why something is \
          absent is a named string field beside it: nothing is left out. Reads of the loop (status, alife, object, \
          find) answer between two of its ticks, paused or not. Works with no panel open. A count or span past its \
          bound is refused.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "what": {
              "type": "string",
              "enum": ["status", "alife", "events", "object", "find", "frame", "weather", "sound"]
            },
            "rows": {
              "type": "integer",
              "minimum": 0,
              "maximum": GameReadSubject::MOST_ROWS,
              "description": "alife: rows of online objects and of squads; events: events listed, the newest first; \
                find: objects found; 50 unless given, 200 at most"
            },
            "after_tick": {
              "type": "integer",
              "minimum": 0,
              "maximum": GameReadSubject::MOST_TICK,
              "description": "events: only those told at a later tick, as a `newestTick` gave it; every one kept \
                unless given"
            },
            "object_id": {
              "type": "integer",
              "minimum": 0,
              "maximum": GameReadSubject::MOST_OBJECT_ID,
              "description": "object: the object's id, as an alife row gives it and `inspect` takes it"
            },
            "text": {
              "type": "string",
              "minLength": 1,
              "maxLength": GameReadSubject::MOST_TEXT_CHARS,
              "description": "find: part of a name, section, class or story id, or an id, ignoring case; not blank"
            },
            "sections": {
              "type": "array",
              "items": {
                "type": "string",
                "enum": ["times", "phases", "groups", "passes", "sizes", "counts", "memory", "graph"]
              },
              "description": "frame: the sections answered, all but groups and graph unless given"
            },
            "seconds": {
              "type": "number",
              "exclusiveMinimum": 0,
              "maximum": GameReadSubject::MOST_SECONDS,
              "description": "frame: how far back the frame times are summed, 5 unless given, 10 at most"
            },
            "voices": {
              "type": "integer",
              "minimum": 0,
              "maximum": GameReadSubject::MOST_ROWS,
              "description": "sound: voices listed, the loudest first, 50 unless given, 200 at most"
            }
          },
          "required": ["what"],
          "additionalProperties": false
        }
      },
      {
        "name": "game_pose",
        "description": "Stand a camera at a position looking at a target, both in engine space. `actor` (the default) \
          stands the actor there, a walking one moved with it, as a recorded command the loop takes (refused in a \
          replay; while paused, taken once the game steps). `free` stands a free camera there, starting its flight \
          where none flies (as `free_camera on`), the actor left standing: presentation's alone, so it is taken at \
          once while paused and during a replay, sends the loop nothing and holds for a capture. Streaming, the \
          sound's listener and a pick follow the free camera; A-Life's switch stays with the actor, so objects \
          beyond its offline distance from the actor are not drawn. `free_camera off` (or Escape) puts the view back \
          on the actor. The console's `pose <x> <y> <z> [<tx> <ty> <tz>] [free]` stands the same, held to the same \
          bounds; its `goto <id>` stands the free camera a few metres off an object of the actor's level, looking at \
          it, and `find <text>` finds the object's id.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "position": point("Where the camera stands"),
            "target": point("The point it looks at"),
            "camera": {
              "type": "string",
              "enum": ["actor", "free"],
              "description": "Which camera stands there: the actor's unless given, or a free camera"
            }
          },
          "required": ["position", "target"],
          "additionalProperties": false
        }
      },
      {
        "name": "game_input",
        "description": "Play keyboard and mouse input into the game, as the window would deliver it, and answer once \
          the last step has run out, its last wait included. Steps run in order, after any played before: press, down \
          and up a key by SDL's name (`W`, `Grave` opens the console, `Return`, `Escape`, `Space`, `Left Shift`, \
          `Up`); text typed while the console is open; turn (`dx`, `dy` mouse counts over `ms`, 300 unless given, a \
          motion each tick); move (`dx`, `dy` in one event; `x`, `y` also place the pointer); click at `x`, `y`; \
          mouse_down and mouse_up at `x`, `y`; drag from `x`, `y` to `to_x`, `to_y` over `ms` (300 unless given), \
          which drags a panel by its title or a value field; wheel; wait `ms`. To walk, hold the key: down `W`, wait \
          the time, up `W` (the actor runs about 2.8 m/s); a press is a tap, held 40 ms, which moves the actor about 4 \
          cm. To steer, turn, before walking or while the key is held: a count is 0.0025 rad at the default \
          sensitivity, so `dx` 628 turns 90 degrees right, `dy` positive looks down. A move turns the whole count in \
          one frame, a jump of the view that bends a walk: use it for one jump of the look or to place the pointer. A \
          game_pose on a walking actor moves it at once and stops it, a key still held walking it on from standing. \
          The free camera turns the same way while it flies. Steps with no wait between them arrive in one frame: hold \
          a button with mouse_down, wait 50 ms, the moves with waits, mouse_up (a drag waits by itself); wait about \
          100 ms after opening the console before typing. Refused: waits, presses, turns and drags past 20 s in all, a \
          count past 100000, a place past 100000 pixels, a wheel past 1000 lines. Keys this bridge holds down are let \
          go as it detaches.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "inputs": {
              "type": "array",
              "description": "The steps, in order",
              "items": {
                "type": "object",
                "properties": {
                  "type": {
                    "type": "string",
                    "enum": [
                      "press", "down", "up", "text", "turn", "move", "click", "mouse_down", "mouse_up", "drag", "wheel",
                      "wait"
                    ]
                  },
                  "key": {
                    "type": "string",
                    "maxLength": GameInput::MOST_KEY_CHARS,
                    "description": "SDL's name for the key: press, down, up"
                  },
                  "text": {
                    "type": "string",
                    "maxLength": GameInput::MOST_TEXT_CHARS,
                    "description": "What to type: text"
                  },
                  "dx": {
                    "type": "number",
                    "minimum": -GameInput::MOST_COUNTS,
                    "maximum": GameInput::MOST_COUNTS,
                    "description": "Mouse counts, right for more: turn, move"
                  },
                  "dy": {
                    "type": "number",
                    "minimum": -GameInput::MOST_COUNTS,
                    "maximum": GameInput::MOST_COUNTS,
                    "description": format!(
                      "Mouse counts, down for more: turn, move; wheel lines, up for more, {} at most either way: wheel",
                      GameInput::MOST_WHEEL_LINES
                    )
                  },
                  "x": place("Pointer position in window coordinates: click, mouse_down, mouse_up, a drag's start; \
                    move with y (without, the pointer stays)"),
                  "y": place("Pointer position in window coordinates: as x"),
                  "to_x": place("Where a drag ends: drag"),
                  "to_y": place("Where a drag ends: drag"),
                  "button": {
                    "type": "string",
                    "enum": ["left", "right", "middle"],
                    "description": "click, mouse_down, mouse_up, drag; left unless given"
                  },
                  "ms": {
                    "type": "integer",
                    "minimum": 0,
                    "maximum": longest_ms,
                    "description": "How long: wait; turn and drag, 300 unless given; the steps' times summed are held \
                      to the same bound"
                  }
                },
                "required": ["type"],
                "additionalProperties": false
              }
            }
          },
          "required": ["inputs"],
          "additionalProperties": false
        }
      },
      {
        "name": "game_console",
        "description": "Run a line in the game's console, as typed into its drawer, and answer its lines. `help` lists \
          the commands; `help <command>` says how one is written and lists the values each of its words takes (`help \
          draw`, `help debug_view`); `help <variable>` says what a setting takes and the bounds it is held to. `list \
          <part>` lists the variables (the settings, by dotted path); a variable alone shows it, with a value sets \
          it, as `view.shadows.resolution 2048`. A refused line is an error.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "line": {
              "type": "string",
              "maxLength": GameRequestKind::MOST_LINE_CHARS,
              "description": "The line, as `noclip` or `list shadows`"
            }
          },
          "required": ["line"],
          "additionalProperties": false
        }
      },
      {
        "name": "game_wait",
        "description": "Wait in the game for exactly one goal: `tick` (the loop's latest frame at that tick), `ticks` \
          (that many past the latest as the game takes the request), `game_seconds` (that much game time past the \
          latest frame's), `log` (a record whose message or target holds the text, case and all, logged after the \
          game took the request) or `flow` (the game's flow standing at `menu`, `loading` or `playing`, as game_read \
          `status` gives it: pass `console` `start all` with `flow` `playing` to wait for a game started late, or \
          `stop` with `menu`). Answers `met`, the `flow`, the tick, time of day and simulation state (`simState`) it \
          stood at (null with no game), and the record met. A tick or time goal fails at once while the game is \
          paused short of it (`pause`; a `step` that ends short fails as it ends) or its loop stopped, and every goal \
          fails at `timeout_ms` naming where it stood. A log wait sees only the records the logger takes at the \
          levels standing (`log_level`), and never a console line's own echo (`xrf_game::console::line`), its own `console` line's or \
          another's: only what the game logs otherwise meets it. The bridge takes one request at a time, so pass \
          `console` to run a line once the wait is armed, as `game_console` runs it (`step 10` with `ticks` 10, \
          `pause` with `log` `Game loop paused`); its answer comes with the wait's.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "tick": { "type": "integer", "minimum": 0, "description": "The tick the loop's latest frame reaches" },
            "ticks": { "type": "integer", "minimum": 0, "description": "Ticks past the latest frame" },
            "game_seconds": { "type": "number", "minimum": 0, "description": "Game seconds past the latest frame" },
            "log": {
              "type": "string",
              "minLength": 1,
              "maxLength": GameWaitUntil::LONGEST_TEXT,
              "description": "Text a record's message or target holds, as written"
            },
            "flow": {
              "type": "string",
              "enum": ["menu", "loading", "playing"],
              "description": "Where the game's flow stands: the menu with no game, a load, or a game played"
            },
            "timeout_ms": {
              "type": "integer",
              "minimum": 0,
              "maximum": GameWaitRequest::MOST_TIMEOUT_MS,
              "description": "How long the game waits, 30000 unless given, 120000 at most"
            },
            "console": {
              "type": "string",
              "maxLength": GameRequestKind::MOST_LINE_CHARS,
              "description": "A console line run once the wait is armed"
            }
          },
          "additionalProperties": false
        }
      },
      {
        "name": "game_capture",
        "description": "Write the view's next frame to a PNG file in the game's captures folder and answer once the \
          file is written, so it can be read next: `path`, the picture's `widthPx` and `heightPx`, the file's \
          `sizeBytes`, and the `metadata` the PNG carries in its `xrf-game` text chunk (the kind, level, tick, time \
          of day, seed, whether paused or replaying, what the view follows and the camera it was drawn through, \
          the weather cycle, what is drawn and the debug view, the drawn and render sizes, the antialiasing, the \
          version). `mode` `tools` (the default) is the frame the window presents, the developer's readouts, \
          panels, menu bar and what `draw` draws included: how a panel is read. `clean` is the world alone, drawn \
          again by the renderer's screenshot with no developer layer, no `draw` overlay, no volumes, no outline of the \
          inspected object and no actor marker; a `debug_view` shows in both. Written off the game's main thread; \
          a frame not drawn within 10 s, or eight shots still being written, is refused with its reason. Taken \
          while paused, from a free camera and in a replay; while the level loads a `tools` capture takes the \
          loading view.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "mode": {
              "type": "string",
              "enum": ["tools", "clean"],
              "description": "What the picture holds: `tools` (the default), the presented frame; `clean`, the \
                world alone"
            }
          },
          "additionalProperties": false
        }
      },
      {
        "name": "game_log",
        "description": "The newest records of a game's log, read from disk: the driven game's while one is driven, \
          else the newest log, which the answer's first line says; works while no game runs, or after one crashed. \
          A record is its first line and its indented further lines, kept or dropped whole. The answer starts with \
          the log's path and a `Mark:`; pass that mark as `after` to read only what was logged since, which also \
          says when the log is a new game's file.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "lines": {
              "type": "integer",
              "minimum": 1,
              "maximum": GameLogQuery::MOST_LINES,
              "description": "Lines the records may take, 100 unless given, 2000 at most; the newest record is whole"
            },
            "level": {
              "type": "string",
              "enum": ["error", "warn", "info", "debug", "trace"],
              "description": "The least level shown, every level unless given"
            },
            "match": {
              "type": "string",
              "maxLength": GameLogQuery::LONGEST_MATCH,
              "description": "Text a record's message or target holds, case aside"
            },
            "after": mark()
          },
          "additionalProperties": false
        }
      },
      {
        "name": "game_errors",
        "description": "The warnings and errors of a game's log since the game started, read from disk, the driven \
          game's while one is driven, else the newest log, which the answer's first line says: each \
          panic first and whole with its backtrace, then the rest grouped by level, target and identical message \
          with a count and the first and last time, errors first, 40 groups at most. Call it after each step of a \
          check to learn whether anything went wrong; pass its `Mark:` as `after` to see only what came since.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "after": mark()
          },
          "additionalProperties": false
        }
      },
      {
        "name": "game_quit",
        "description": "Quit the game driven: one started by game_start is waited for until it exits; an attached one \
          is asked to quit, as its close button does. To leave an attached game running, use game_detach.",
        "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
      }
    ])
  }

  /// Calls tool `name` with `arguments`; `None` for unknown tools. Arguments not in the schema are refused first
  /// (`check_names`), and game requests are parsed as wire requests, so bridge and game apply one check
  /// (`GameRequestKind::check`).
  pub(crate) fn call(bridge: &mut GameBridge, name: &str, arguments: &Value) -> Option<Result<String, GameFailure>> {
    let schema: Value = Self::list().as_array()?.iter().find(|tool| tool["name"] == name)?["inputSchema"].clone();

    if let Err(failure) = Self::check_names(name, &schema, arguments) {
      return Some(Err(failure));
    }

    Some(match name {
      "game_start" => GameLaunch::of(arguments)
        .map_err(GameFailure::refused)
        .and_then(|launch| bridge.start(&launch)),
      "game_attach" => bridge.attach(),
      "game_detach" => bridge.detach(),
      "game_read" => Self::read_request("read", arguments).and_then(|kind| bridge.ask(kind)),
      "game_pose" => Self::read_request("pose", arguments).and_then(|kind| bridge.ask(kind)),
      "game_input" => Self::read_request("input", arguments).and_then(|kind| bridge.ask(kind)),
      "game_console" => Self::read_request("console", arguments).and_then(|kind| bridge.ask(kind)),
      "game_wait" => Self::read_wait(arguments).and_then(|request| bridge.wait(request)),
      "game_capture" => Self::read_request("capture", arguments).and_then(|kind| bridge.ask(kind)),
      "game_log" => GameLogQuery::of(arguments)
        .map_err(GameFailure::refused)
        .and_then(|query| bridge.read_log(&query)),
      "game_errors" => GameLogQuery::read_mark(arguments)
        .map_err(GameFailure::refused)
        .and_then(|after| bridge.read_errors(after.as_ref())),
      "game_quit" => bridge.quit(),
      _ => return None,
    })
  }

  /// Refuses non-object `arguments` or names not in tool `name`'s `schema`, listing the valid ones, so misspelt
  /// arguments never silently take defaults.
  fn check_names(name: &str, schema: &Value, arguments: &Value) -> Result<(), GameFailure> {
    let known: Vec<&str> = schema["properties"]
      .as_object()
      .map(|properties| properties.keys().map(String::as_str).collect())
      .unwrap_or_default();
    let given: &Map<String, Value> = arguments
      .as_object()
      .ok_or_else(|| GameFailure::refused(format!("{name}'s arguments must be an object")))?;
    let unknown: Vec<&str> = given
      .keys()
      .map(String::as_str)
      .filter(|given| !known.contains(given))
      .collect();

    if unknown.is_empty() {
      return Ok(());
    }

    let taken: String = match known.is_empty() {
      true => String::from("it takes none"),
      false => format!("it takes {}", known.join(", ")),
    };

    Err(GameFailure::refused(format!(
      "{name} takes no argument {}; {taken}",
      unknown.join(", ")
    )))
  }

  /// Parses a `kind` request from `arguments` as the wire parses its lines.
  fn read_request(kind: &str, arguments: &Value) -> Result<GameRequestKind, GameFailure> {
    let mut line: Map<String, Value> = arguments.as_object().cloned().unwrap_or_default();

    line.insert(String::from("kind"), Value::from(kind));

    serde_json::from_value(Value::Object(line))
      .map_err(|error| GameFailure::refused(format!("the arguments do not read: {error}")))
  }

  /// Parses `game_wait` arguments: exactly one goal, a timeout, and an optional console line run once armed; refuses
  /// none, several goals or mistyped values before sending.
  fn read_wait(arguments: &Value) -> Result<GameWaitRequest, GameFailure> {
    let invalid = |what: &str| GameFailure::refused(format!("'{what}' must be a whole number at or above 0"));
    let mut goals: Vec<GameWaitUntil> = Vec::new();

    if let Some(tick) = arguments.get("tick") {
      goals.push(GameWaitUntil::Tick {
        tick: tick.as_u64().ok_or_else(|| invalid("tick"))?,
      });
    }

    if let Some(ticks) = arguments.get("ticks") {
      goals.push(GameWaitUntil::Ticks {
        ticks: ticks.as_u64().ok_or_else(|| invalid("ticks"))?,
      });
    }

    if let Some(seconds) = arguments.get("game_seconds") {
      goals.push(GameWaitUntil::GameSeconds {
        seconds: seconds
          .as_f64()
          .ok_or_else(|| GameFailure::refused("'game_seconds' must be a number"))?,
      });
    }

    if arguments.get("log").is_some() {
      goals.push(GameWaitUntil::Log {
        text: Self::read_text(arguments, "log")?.to_owned(),
      });
    }

    if let Some(flow) = arguments.get("flow") {
      goals.push(GameWaitUntil::Flow {
        flow: serde_json::from_value(flow.clone())
          .map_err(|_| GameFailure::refused("'flow' must be one of 'menu', 'loading' or 'playing'"))?,
      });
    }

    let timeout_ms: Option<u64> = match arguments.get("timeout_ms") {
      Some(timeout) => Some(timeout.as_u64().ok_or_else(|| invalid("timeout_ms"))?),
      None => None,
    };
    let console: Option<String> = match arguments.get("console") {
      Some(_) => Some(Self::read_text(arguments, "console")?.to_owned()),
      None => None,
    };
    let [until] = <[GameWaitUntil; 1]>::try_from(goals).map_err(|goals| {
      GameFailure::refused(format!(
        "name exactly one of 'tick', 'ticks', 'game_seconds', 'log' or 'flow' to wait for, not {}",
        goals.len()
      ))
    })?;

    Ok(GameWaitRequest {
      until,
      timeout_ms,
      console,
    })
  }

  /// Reads text argument `name`.
  ///
  /// # Errors
  ///
  /// Returns an error when it is missing or not text.
  fn read_text<'a>(arguments: &'a Value, name: &str) -> Result<&'a str, GameFailure> {
    arguments
      .get(name)
      .and_then(Value::as_str)
      .ok_or_else(|| GameFailure::refused(format!("'{name}' must be a string")))
  }
}
