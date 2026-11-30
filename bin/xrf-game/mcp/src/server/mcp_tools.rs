use serde_json::{Value, json};
use xrf_error::{XrfError, XrfResult};

use crate::bridge::game_bridge::GameBridge;
use crate::bridge::game_launch::GameLaunch;
use crate::bridge::game_log_query::GameLogQuery;
use crate::wire::game_input::GameInput;
use crate::wire::game_pose_camera::GamePoseCamera;
use crate::wire::game_read_subject::GameReadSubject;
use crate::wire::game_request_kind::GameRequestKind;
use crate::wire::game_wait_request::GameWaitRequest;
use crate::wire::game_wait_until::GameWaitUntil;

/// The bridge's tools: their names, what an agent reads of each, the arguments they take, and the bridge call each
/// makes.
pub(crate) struct McpTools;

impl McpTools {
  /// Every tool as `tools/list` answers it.
  pub(crate) fn list() -> Value {
    let point = |what: &str| json!({ "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3, "description": what });

    json!([
      {
        "name": "game_start",
        "description": "Start the native game on a level of an X-Ray game tree and wait until it shows it; a first run \
          compiles shaders for a while. One game at a time. Unset, each option is the game's default: the camera \
          flies (`mode` `fly`), a new seed is made from the clock and logged, the game runs, the settings file's \
          preset and values hold, and the window's keyboard and mouse play. Pass `window_input` `off` when testing, \
          checking, measuring or capturing: input reaching the focused window has moved the player in earlier runs, \
          and off only this bridge's input plays. Leave it on when the user asked for help in a game they play or \
          will test after your setup, or hand it back once the scene is set with game_console `window_input on`. A \
          person at the machine can take the input back with Ctrl+Shift+F10, after which the pose may move; \
          game_read `status` tells whether it plays (`windowInput`). \
          Contradictions (`replay` with `record`, or with `level`, `mode` or `seed`, which a replay takes from its \
          recording) and values past their bounds are refused before a game starts.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "root": {
              "type": "string",
              "minLength": 1,
              "maxLength": GameLaunch::LONGEST_PATH,
              "description": "The game tree's root folder: an installation, volumes or gamedata"
            },
            "level": {
              "type": "string",
              "minLength": 1,
              "maxLength": GameLaunch::LONGEST_NAME,
              "description": "The level's name, as `zaton`; needed unless `replay` names a recording"
            },
            "mode": {
              "type": "string",
              "enum": ["fly", "walk"],
              "description": "How the player moves: `fly` (the default) or `walk` on foot over the level's collision"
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
              "description": "A recording to step again on this tree, its level, seed and mode its own"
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
        "description": "Attach to a game the user started by hand with `--listen`, instead of starting one, and drive it \
          with every other tool. Reads how from the game's attach.json; one game at a time.",
        "inputSchema": { "type": "object", "properties": {} }
      },
      {
        "name": "game_detach",
        "description": "Stop driving the game attached to, leaving it running; a game started by game_start is quit \
          instead.",
        "inputSchema": { "type": "object", "properties": {} }
      },
      {
        "name": "game_read",
        "description": "Read, as JSON, what a developer panel shows: `status` (level, tick, time of day and factor, \
          the actor's camera, `view` (`actor` or `free`) and `freeCamera` while one flies, A-Life's counts, whether \
          a replay plays, `windowInput` `on` or `off`, `drawn`: what `draw` draws into the view, `debugView`: the \
          picture `debug_view` shows, `off` for the normal one, `memory`: the readout's bytes, the process's own \
          commit and the GPU's memory used against its budget), `alife` (status, last update, the online objects and \
          squads nearest the player), `object` (one record by id, as `inspect` takes it), `frame` (the frame times \
          summed, the frame report's sections), `weather` (cycle, effect, offered lists, the view's report and its \
          mix) or `sound` (heard or why not, listener, voices loudest first, music, mixer, acoustics). Positions in \
          engine space, units in field names; reads of the loop answer at its next tick. Works with no panel open.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "what": { "type": "string", "enum": ["status", "alife", "object", "frame", "weather", "sound"] },
            "rows": {
              "type": "integer",
              "minimum": 0,
              "maximum": 200,
              "description": "alife: rows of online objects and of squads, 50 unless given, 200 at most"
            },
            "object_id": {
              "type": "integer",
              "minimum": 0,
              "description": "object: the object's id, as an alife row gives it and `inspect` takes it"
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
              "maximum": 10,
              "description": "frame: how far back the frame times are summed, 5 unless given, 10 at most"
            },
            "voices": {
              "type": "integer",
              "minimum": 0,
              "maximum": 200,
              "description": "sound: voices listed, the loudest first, 50 unless given, 200 at most"
            }
          },
          "required": ["what"]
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
          on the actor.",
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
          "required": ["position", "target"]
        }
      },
      {
        "name": "game_input",
        "description": "Play keyboard and mouse input into the game, as the window would deliver it, and answer once \
          the last step is delivered. Steps run in order, after any played before: press, down and up a key by SDL's \
          name (`W`, `Grave` opens the console, `Return`, `Escape`, `Space`, `Left Shift`, `Up`); text typed while \
          the console is open; turn (`dx`, `dy` mouse counts over `ms`, 300 unless given, a motion each tick); move \
          (`dx`, `dy` in one event; `x`, `y` also place the pointer); click at `x`, `y`; mouse_down and mouse_up at \
          `x`, `y`; drag from `x`, `y` to `to_x`, `to_y` over `ms` (300 unless given), which drags a panel by its \
          title or a value field; wheel; wait `ms`. To walk, hold the key: down `W`, wait the time, up `W` (the \
          actor runs about 2.8 m/s); a press is a tap, held 40 ms, which moves the actor about 4 cm. To steer, turn, \
          before walking or while the key is held: a count is 0.0025 rad at the default sensitivity, so `dx` 628 \
          turns 90 degrees right, `dy` positive looks down. A move turns the whole count in one frame, a jump of the \
          view that bends a walk: use it for one jump of the look or to place the pointer. A game_pose on a walking \
          actor moves it at once and stops it, a key still held walking it on from standing. The free camera turns \
          the same way while it flies. Steps with no \
          wait between them arrive in one frame: hold a button with mouse_down, wait 50 ms, the moves with waits, \
          mouse_up (a drag waits by itself); wait about 100 ms after opening the console before typing. Waits, \
          presses, turns and drags total at most 20 s; a count past 100000 is refused.",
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
                  "key": { "type": "string", "description": "SDL's name for the key: press, down, up" },
                  "text": { "type": "string", "description": "What to type: text" },
                  "dx": {
                    "type": "number",
                    "minimum": -GameInput::MOST_COUNTS,
                    "maximum": GameInput::MOST_COUNTS,
                    "description": "Mouse counts, right for more: turn, move"
                  },
                  "dy": {
                    "type": "number",
                    "description": "Mouse counts, down for more: turn, move, within dx's bounds; wheel lines: wheel"
                  },
                  "x": {
                    "type": "number",
                    "description": "Pointer position in window coordinates: click, mouse_down, mouse_up, a drag's \
                      start; move with y (without, the pointer stays)"
                  },
                  "y": { "type": "number", "description": "Pointer position in window coordinates: as x" },
                  "to_x": { "type": "number", "description": "Where a drag ends: drag" },
                  "to_y": { "type": "number", "description": "Where a drag ends: drag" },
                  "button": {
                    "type": "string",
                    "enum": ["left", "right", "middle"],
                    "description": "click, mouse_down, mouse_up, drag; left unless given"
                  },
                  "ms": {
                    "type": "integer",
                    "minimum": 0,
                    "description": "How long: wait; turn and drag, 300 unless given"
                  }
                },
                "required": ["type"]
              }
            }
          },
          "required": ["inputs"]
        }
      },
      {
        "name": "game_console",
        "description": "Run a line in the game's console, as typed into its drawer, and answer its lines. `help` lists \
          the commands, `list <part>` the variables (the settings, by dotted path); a variable alone shows it, with a \
          value sets it, as `view.shadows.resolution 2048`. A refused line is an error.",
        "inputSchema": {
          "type": "object",
          "properties": { "line": { "type": "string", "description": "The line, as `noclip` or `list shadows`" } },
          "required": ["line"]
        }
      },
      {
        "name": "game_wait",
        "description": "Wait in the game for exactly one goal: `tick` (the loop's latest frame at that tick), `ticks` \
          (that many past the latest as the game takes the request), `game_seconds` (that much game time past the \
          latest frame's) or `log` (a record whose message or target holds the text, case and all, logged after the \
          game took the request). Answers `met`, the tick, time of day and pace it stood at, and the record met. A \
          tick or time goal fails at once while the game is paused short of it (`pause`; a `step` that ends short \
          fails as it ends) or its loop stopped, and every goal fails at `timeout_ms` naming the tick it stood at. A \
          log wait sees only the records the logger takes at the levels standing (`log_level`), and never a console \
          line's own echo (`xrf_game::console::line`), its own `console` line's or another's: only what the game logs \
          otherwise meets it. The bridge takes one request at a time, so pass `console` to run a line once the wait \
          is armed, as `game_console` runs it (`step 10` with `ticks` 10, `pause` with `log` `Game loop paused`); \
          its answer comes with the wait's.",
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
            "timeout_ms": {
              "type": "integer",
              "minimum": 0,
              "maximum": GameWaitRequest::MOST_TIMEOUT_MS,
              "description": "How long the game waits, 30000 unless given, 120000 at most"
            },
            "console": { "type": "string", "description": "A console line run once the wait is armed" }
          }
        }
      },
      {
        "name": "game_capture",
        "description": "Read the window's next frame back to a PNG file and answer its path.",
        "inputSchema": { "type": "object", "properties": {} }
      },
      {
        "name": "game_log",
        "description": "The newest records of the game's newest log, read from disk: works while no game runs, or \
          after one crashed. A record is its first line and its indented further lines, kept or dropped whole. The \
          answer starts with the log's path and a `Mark:`; pass that mark as `after` to read only what was logged \
          since, which also says when the log is a new game's file.",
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
            "after": { "type": "string", "description": "A mark an earlier game_log or game_errors answered" }
          }
        }
      },
      {
        "name": "game_errors",
        "description": "The warnings and errors of the game's newest log since the game started, read from disk: each \
          panic first and whole with its backtrace, then the rest grouped by level, target and identical message \
          with a count and the first and last time, errors first, 40 groups at most. Call it after each step of a \
          check to learn whether anything went wrong; pass its `Mark:` as `after` to see only what came since.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "after": { "type": "string", "description": "A mark an earlier game_log or game_errors answered" }
          }
        }
      },
      {
        "name": "game_quit",
        "description": "Quit the game driven: one started by game_start is waited for until it exits; an attached one \
          is asked to quit, as its close button does. To leave an attached game running, use game_detach.",
        "inputSchema": { "type": "object", "properties": {} }
      }
    ])
  }

  /// Calls the tool named `name` with `arguments`, none for a tool there is none of.
  pub(crate) fn call(bridge: &mut GameBridge, name: &str, arguments: &Value) -> Option<XrfResult<String>> {
    Some(match name {
      "game_start" => GameLaunch::of(arguments).and_then(|launch| bridge.start(&launch)),
      "game_attach" => bridge.attach(),
      "game_detach" => bridge.detach(),
      "game_read" => Self::read_subject(arguments).and_then(|subject| bridge.ask(GameRequestKind::Read { subject })),
      "game_pose" => Self::read_point(arguments, "position").and_then(|position| {
        let target: [f32; 3] = Self::read_point(arguments, "target")?;
        let camera: GamePoseCamera = Self::read_pose_camera(arguments)?;

        bridge.ask(GameRequestKind::Pose {
          position,
          target,
          camera,
        })
      }),
      "game_input" => Self::read_inputs(arguments).and_then(|inputs| bridge.ask(GameRequestKind::Input { inputs })),
      "game_console" => Self::read_text(arguments, "line")
        .and_then(|line| bridge.ask(GameRequestKind::Console { line: line.to_owned() })),
      "game_wait" => Self::wait(bridge, arguments),
      "game_capture" => bridge.ask(GameRequestKind::Capture),
      "game_log" => GameLogQuery::of(arguments).and_then(|query| bridge.read_log(&query)),
      "game_errors" => GameLogQuery::read_mark(arguments).and_then(|after| bridge.read_errors(after.as_ref())),
      "game_quit" => bridge.quit(),
      _ => return None,
    })
  }

  /// Waits for the one goal `game_wait`'s arguments name, within their timeout, running their console line once armed;
  /// refused before anything is sent where they name no goal or more than one, or a value of the wrong kind.
  fn wait(bridge: &mut GameBridge, arguments: &Value) -> XrfResult<String> {
    let invalid = |what: &str| XrfError::new_invalid_error(format!("'{what}' must be a whole number at or above 0"));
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
          .ok_or_else(|| XrfError::new_invalid_error("'game_seconds' must be a number"))?,
      });
    }

    if arguments.get("log").is_some() {
      goals.push(GameWaitUntil::Log {
        text: Self::read_text(arguments, "log")?.to_owned(),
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
      XrfError::new_invalid_error(format!(
        "name exactly one of 'tick', 'ticks', 'game_seconds' or 'log' to wait for, not {}",
        goals.len()
      ))
    })?;

    bridge.wait(GameWaitRequest {
      until,
      timeout_ms,
      console,
    })
  }

  /// What `game_read`'s arguments ask to read, refused before anything is sent where they do not read as a subject.
  fn read_subject(arguments: &Value) -> XrfResult<GameReadSubject> {
    serde_json::from_value(arguments.clone()).map_err(|error| {
      XrfError::new_invalid_error(format!(
        "'what' and its arguments do not read as a subject to read: {error}"
      ))
    })
  }

  /// The steps `game_input`'s arguments play, refused before anything is sent where they do not read as steps or one
  /// cannot be played (`GameInput::check`).
  fn read_inputs(arguments: &Value) -> XrfResult<Vec<GameInput>> {
    let inputs: &Value = arguments
      .get("inputs")
      .ok_or_else(|| XrfError::new_invalid_error("'inputs' must be a list of steps"))?;
    let inputs: Vec<GameInput> = serde_json::from_value(inputs.clone())
      .map_err(|error| XrfError::new_invalid_error(format!("'inputs' is not a list of steps: {error}")))?;

    match inputs.iter().find_map(GameInput::check) {
      Some(reason) => Err(XrfError::new_invalid_error(reason)),
      None => Ok(inputs),
    }
  }

  fn read_text<'a>(arguments: &'a Value, name: &str) -> XrfResult<&'a str> {
    arguments
      .get(name)
      .and_then(Value::as_str)
      .ok_or_else(|| XrfError::new_invalid_error(format!("'{name}' must be a string")))
  }

  /// Which camera `game_pose`'s arguments stand, the actor's where they name none; refused before anything is sent
  /// where they name another.
  fn read_pose_camera(arguments: &Value) -> XrfResult<GamePoseCamera> {
    arguments.get("camera").map_or(Ok(GamePoseCamera::Actor), |camera| {
      serde_json::from_value(camera.clone())
        .map_err(|_| XrfError::new_invalid_error("'camera' must be \"actor\" or \"free\""))
    })
  }

  fn read_point(arguments: &Value, name: &str) -> XrfResult<[f32; 3]> {
    let invalid = || XrfError::new_invalid_error(format!("'{name}' must be three finite numbers"));
    let items: &Vec<Value> = arguments.get(name).and_then(Value::as_array).ok_or_else(invalid)?;
    // A number past `f32`'s range would turn infinite and write as JSON's null, a line the game cannot read.
    let numbers: Vec<f32> = items
      .iter()
      .filter_map(Value::as_f64)
      .map(|number| number as f32)
      .filter(|number| number.is_finite())
      .collect();

    numbers.try_into().map_err(|_| invalid())
  }
}
