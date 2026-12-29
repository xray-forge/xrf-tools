use std::sync::LazyLock;
use std::time::Duration;

use serde_json::{Map, Value, json};
use xrf_game_wire::{
  GameAvailability, GameConsoleCommandDescription, GameConsoleResult, GameDescriptionDigest, GameInput, GameLaunch,
  GameRequestKind, GameWaitRequest, GameWaitUntil,
};

use crate::bridge::game_bridge::GameBridge;
use crate::bridge::game_described::GameDescribed;
use crate::bridge::game_failure::GameFailure;
use crate::bridge::log::game_log_mark::GameLogMark;
use crate::bridge::log::game_log_query::GameLogQuery;
use crate::server::mcp_arguments::McpArguments;
use crate::server::mcp_exposed_tool::McpExposedTool;
use crate::server::mcp_read_tool::McpReadTool;
use crate::server::mcp_tool_result::McpToolResult;

/// Tools of the bridge, listed from one game description at one run level: names, descriptions, schemas and calls.
///
/// The list holds the bridge's own tools, `game_read` (`McpReadTool`) and one tool per command the game exposes. An
/// exposed command is called with a `command` request and answers its lines as text and its typed answer as structured
/// content.
pub(crate) struct McpTools {
  /// Tools `tools/list` answers: the bridge's own, `game_read`, then exposed commands in the description's order.
  listed: Value,
  /// Tool of the described reads; `None` when there are none.
  read: Option<McpReadTool>,
  /// Tools of exposed commands, in the order listed.
  exposed: Vec<McpExposedTool>,
  /// Digest of the description listed from; `None` when only the bridge's own tools are listed.
  digest: Option<GameDescriptionDigest>,
  /// Whether every exposed command is listed, or only those available in a release run.
  is_development: bool,
}

impl McpTools {
  /// Default time for a verified replay to end, in seconds, including a windowed first run's shader compile.
  pub(crate) const REPLAY_WAIT_S: u64 = 600;

  /// Maximum time a call may give a verified replay to end, in seconds.
  pub(crate) const MOST_REPLAY_WAIT_S: u64 = 3_600;

  /// Goals of `game_wait`, exactly one per call.
  const WAIT_GOALS: [WaitGoal; 7] = [
    WaitGoal {
      argument: "tick",
      field: "tick",
    },
    WaitGoal {
      argument: "ticks",
      field: "ticks",
    },
    WaitGoal {
      argument: "game_seconds",
      field: "seconds",
    },
    WaitGoal {
      argument: "log",
      field: "text",
    },
    WaitGoal {
      argument: "flow",
      field: "flow",
    },
    WaitGoal {
      argument: "level_loaded",
      field: "level",
    },
    WaitGoal {
      argument: "level_active",
      field: "level",
    },
  ];

  /// Creates the tool list from `described`; without it, only the bridge's own tools.
  ///
  /// A release run lists only commands available in it, and calling another is an unknown tool. A command whose tool
  /// name is already listed is skipped with a warning.
  pub(crate) fn new(described: Option<&GameDescribed>, is_development: bool) -> Self {
    static OWN: LazyLock<Value> = LazyLock::new(McpTools::create_own);

    let mut tools: Vec<Value> = OWN.as_array().cloned().unwrap_or_default();
    let mut exposed: Vec<McpExposedTool> = Vec::new();

    if let Some(described) = described {
      Self::enumerate_start(&mut tools, described);
    }

    let read: Option<McpReadTool> = described.and_then(|described| McpReadTool::of(&described.description.reads));

    tools.extend(read.as_ref().map(McpReadTool::create_tool));

    for command in described
      .iter()
      .flat_map(|described| &described.description.console.commands)
      .filter(|command| is_development || command.availability == GameAvailability::Release)
    {
      let Some(call) = &command.exposure else {
        continue;
      };
      let tool: String = Self::name_exposed(call);

      if tools.iter().any(|listed| listed["name"] == tool) {
        log::warn!(
          "'{}' is offered as tool '{tool}', which the bridge lists already",
          command.name
        );

        continue;
      }

      tools.push(Self::create_exposed(&tool, command));
      exposed.push(McpExposedTool {
        tool,
        command: command.name.clone(),
      });
    }

    Self {
      listed: Value::Array(tools),
      read,
      exposed,
      digest: described.map(|described| described.digest),
      is_development,
    }
  }

  /// Lists every tool for `tools/list`.
  pub(crate) fn list(&self) -> &Value {
    &self.listed
  }

  /// Returns the digest of the description listed from; `None` when only the bridge's own tools are listed.
  pub(crate) fn get_digest(&self) -> Option<GameDescriptionDigest> {
    self.digest
  }

  /// Returns whether the tools are listed for a development run.
  pub(crate) fn is_development(&self) -> bool {
    self.is_development
  }

  /// Returns tool `name`'s argument schema; `None` for a tool not listed.
  fn find_schema(&self, name: &str) -> Option<&Value> {
    self
      .listed
      .as_array()?
      .iter()
      .find(|tool| tool["name"] == name)
      .map(|tool| &tool["inputSchema"])
  }

  /// Returns the tool name of an exposed `call`: `game_pose` for `pose`.
  fn name_exposed(call: &str) -> String {
    format!("game_{call}")
  }

  /// Adds the values the game's `start` verb lists, such as `difficulty`, as enums to `game_start`'s schema.
  ///
  /// A property without listed values stays bounded text that the game validates.
  fn enumerate_start(tools: &mut [Value], described: &GameDescribed) {
    let Some(start) = described
      .description
      .launch
      .verbs
      .iter()
      .find(|verb| verb.name == GameLaunch::START_VERB)
    else {
      return;
    };
    let Some(properties) = tools
      .iter_mut()
      .find(|tool| tool["name"] == "game_start")
      .and_then(|tool| tool.pointer_mut("/inputSchema/properties"))
      .and_then(Value::as_object_mut)
    else {
      return;
    };

    for argument in start
      .arguments
      .iter()
      .filter(|argument| !argument.possible_values.is_empty())
    {
      if let Some(property) = properties.get_mut(&argument.name) {
        property["enum"] = json!(argument.possible_values);
      }
    }
  }

  /// Creates the tool of an exposed `command` from its help line, input schema and answer schema, if any.
  fn create_exposed(tool: &str, command: &GameConsoleCommandDescription) -> Value {
    let help: String = if command.usage.is_empty() {
      format!("{} - {}", command.name, command.about)
    } else {
      format!("{} {} - {}", command.name, command.usage, command.about)
    };
    let mut listed: Value = json!({
      "name": tool,
      "description": help,
      "inputSchema": command.input,
    });

    if let Some(answer) = &command.answer {
      listed["outputSchema"] = answer.clone();
    }

    listed
  }

  /// Creates the bridge's own tools: names, descriptions and argument schemas.
  fn create_own() -> Value {
    let place = |what: &str| {
      json!({
        "type": "number",
        "minimum": -GameInput::MOST_PLACE,
        "maximum": GameInput::MOST_PLACE,
        "description": what
      })
    };
    let path = |what: &str| {
      json!({
        "type": "string",
        "minLength": 1,
        "maxLength": GameLaunch::LONGEST_PATH,
        "description": what
      })
    };
    let preset = || {
      json!({
        "type": "string",
        "minLength": 1,
        "maxLength": GameLaunch::LONGEST_NAME,
        "description": "Preset to use instead of the one in the settings file, such as `high`"
      })
    };
    let save_every = || {
      json!({
        "type": "integer",
        "minimum": 1,
        "maximum": GameLaunch::MOST_SAVE_EVERY,
        "description": "Ticks between checks of saving, in which the replay's state is saved in memory and loaded \
          back in place. A load that does not restore the saved state stops the game (exit code 1) and keeps the save \
          beside the recording. The digests after each load show whether the loaded game continues as the saved one \
          would. Cannot be used with `record`. None by default"
      })
    };
    let sets = || {
      json!({
        "type": "array",
        "maxItems": GameLaunch::MOST_SETS,
        "items": { "type": "string", "maxLength": GameLaunch::LONGEST_SET },
        "description": "Settings for this run only, each as `path=value`, such as `window.mode=windowed`. They are \
          never saved"
      })
    };
    let no_cache = || {
      json!({
        "type": "boolean",
        "description": "Whether every load derives its data from the tree again and leaves the game's caches unread \
          and unwritten, for a test that must not depend on earlier runs. False by default"
      })
    };
    let offscreen = || {
      json!({
        "type": "boolean",
        "description": "Whether the game opens no window and is drawn offscreen, visible only in captures \
          (`--offscreen`), for a check that should take no place on the desktop or a machine without one. Cannot be \
          used with `draw_hidden` true. False by default"
      })
    };
    // Options of a windowed verify, refused beside a headless one.
    let windowed = |mut schema: Value| {
      let described: String = format!(
        "{}. Only with `headless` false",
        schema["description"].as_str().unwrap_or_default()
      );

      schema["description"] = Value::from(described);

      schema
    };
    let mark = || {
      json!({
        "type": "string",
        "maxLength": GameLogMark::LONGEST,
        "description": "Mark from an earlier answer of game_log or game_errors"
      })
    };
    // A single step may take as long as all of a request's steps together.
    let longest_ms: u64 = u64::try_from(GameInput::LONGEST.as_millis()).unwrap_or(u64::MAX);

    json!([
      {
        "name": "game_start",
        "description": "Start the native game on an X-Ray game tree and wait up to 300 s until it is ready. With \
          `game`, a new game starts. With `load`, the game opens from that save file. Either is \
          ready once it is playing with its level drawn whole, so no game_wait is needed. Without both, the game \
          opens its menu, and game_console `start` starts a game later. A first run compiles shaders for a \
          while, and a game that is not ready in time is stopped. Only one game runs at a time. The answer names the \
          run's level, `development` or `release`. A release run refuses the development commands and options, and \
          lists no tool for them.\n\nAn option left out keeps the game's default: the player walks, the seed comes \
          from the clock and is logged, the game is not paused, the settings file's preset and values apply, the \
          build decides the run's level, and the window's keyboard and mouse control the game. Pass `window_input` \
          `off` for testing, checking, measuring or capturing, so that only this bridge's input plays and none that \
          reaches the focused window moves the player. Leave it on when the user plays or will test the game, or \
          return it with game_console `window_input on` once the scene is set. A person at the machine can take the \
          input back with Ctrl+Shift+F10, after which the pose may change; `windowInput` in game_read `status` shows \
          its state.\n\nThe window is drawn even while covered, or minimised on macOS, at the background frame rate, \
          so loads settle and game_capture works. Pass `draw_hidden` false only for a run that a person watches as a \
          player would. Pass `offscreen` true to open no window, for a check on its own or a machine without a \
          desktop; everything else works the same, captures included.\n\nRefused before a game starts:\n- values past \
          their bounds;\n- `replay` with `load`, `game`, `mode`, `seed` or `difficulty`, which the recording gives, \
          or with `record` naming the same file;\n- `load` with `game`, `seed` or `difficulty`, which the save \
          gives;\n- `seed`, `difficulty`, `record` or `paused` without `game`, `load` or `replay`;\n- `fast_forward` \
          without `replay`.\n\nTo check that a recording replays to its digests, use game_verify_replay.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "root": path("Root directory of the game tree: an installation, volumes or gamedata"),
            "game": {
              "type": "string",
              "minLength": 1,
              "maxLength": GameLaunch::LONGEST_NAME,
              "description": "New game to start, by the name of its definition: `default` for the one that the menu \
                starts, which every tree has, or another that the tree declares. It starts on the level that its \
                actor is placed on"
            },
            "load": path("Save file to open the game from, with the save's own seed. With `record`, the \
              recording starts from it"),
            "mode": {
              "type": "string",
              "enum": ["fly", "walk"],
              "description": "How the player moves: `walk` over the level's collision (the default) or `fly`. A \
                development option, which a release run refuses"
            },
            "seed": {
              "type": "integer",
              "minimum": 0,
              "maximum": GameLaunch::MOST_SEED,
              "description": "Seed of the new game; the same seed starts the same game. From the clock by default"
            },
            "difficulty": {
              "type": "string",
              "minLength": 1,
              "maxLength": GameLaunch::LONGEST_NAME,
              "description": "Difficulty of the new game, one that the game lists for its `start`; the game's own by \
                default. A save keeps it, and game_console `rules difficulty <difficulty>` changes it in a running \
                game"
            },
            "replay": path("Recording to replay on this tree, with its own new game, seed and mode"),
            "record": path("File to record the session to, created anew. With `replay`, the replay is recorded again \
              to its end, with this build's state digests"),
            "paused": {
              "type": "boolean",
              "description": "Whether the game starts paused, until `pause off` or `step`. Drawing goes on, and a new \
                game first runs the one tick that puts its objects online. False by default. A development option, \
                which a release run refuses"
            },
            "fast_forward": {
              "type": "boolean",
              "description": "Whether the replay's ticks run as fast as they can, to reach a recorded moment in \
                seconds. They play no sounds and no shot flashes, since many pass in one frame. After the replay the \
                game plays at its normal rate. False by default"
            },
            "save_every": save_every(),
            "no_cache": no_cache(),
            "preset": preset(),
            "set": sets(),
            "window_input": {
              "type": "string",
              "enum": ["on", "off"],
              "description": "Whether the window's keyboard and mouse control the game: `on` by default, `off` for \
                tests, checks, measurements and captures"
            },
            "draw_hidden": {
              "type": "boolean",
              "description": "Whether frames are drawn, but not presented, while the window is covered, or minimised \
                on macOS, so loads settle and captures work. True by default; false draws nothing while hidden, as in \
                a player's run"
            },
            "offscreen": offscreen(),
            "development": {
              "type": "boolean",
              "description": "Whether this is a development run, which takes the development commands and options and \
                offers their tools (`--development`), or a release run, which refuses them (`--no-development`). \
                False tests a true release run, and true runs a release build as a development one. By default the \
                build decides: development for a dev build, release for a release one"
            }
          },
          "required": ["root"],
          "additionalProperties": false
        }
      },
      {
        "name": "game_verify_replay",
        "description": "Check that a recording replays on this build. Runs the game on it, fast-forwarded, until it \
          exits at the end of the recording. The answer gives the verdict, the seconds taken and the log's lines \
          about the replay. A replay passes when every state digest matched (exit code 0). Otherwise the call fails \
          with `The replay parted from its recording` (exit code 2), and the lines name the tick where it \
          diverged.\n\nBy default the game runs headless, without a window, renderer, audio, settings or control \
          endpoint, so no shaders compile and the verdict comes fastest. Keep this default for every check of a \
          recording. `headless` false runs it in a window with window input off, as game_start does, only to check \
          the windowed replay path, such as a level change's load or the presentation following the replay. `preset`, \
          `set` and `offscreen` work only then.\n\nWith `record`, the replay is recorded again to that file with this \
          build's digests, and passes even when they changed. Use it to keep a recording after an intended change to \
          the state. With `save_every`, the replay also saves its state and loads it back at that interval, and must \
          still pass. A game that ends otherwise, or not within `timeout_s`, fails with the errors of its log. \
          Refused while a game is driven. No game is left driven after.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "root": path("Root directory of the game tree: an installation, volumes or gamedata"),
            "replay": path("Recording to verify, with its own new game, seed and mode"),
            "record": path("File to record the replay again to, created anew, with this build's state digests. Must \
              not be the replayed file"),
            "save_every": save_every(),
            "no_cache": no_cache(),
            "headless": {
              "type": "boolean",
              "description": "Whether the game replays without a window, renderer, audio, settings or control \
                endpoint. True by default, and right for checks; false runs it in a window, to check the windowed \
                replay path"
            },
            "preset": windowed(preset()),
            "set": windowed(sets()),
            "offscreen": windowed(offscreen()),
            "timeout_s": {
              "type": "integer",
              "minimum": 1,
              "maximum": Self::MOST_REPLAY_WAIT_S,
              "description": format!(
                "Seconds the game may take to end, including its load and, in a first windowed run, compiling \
                  shaders; {} by default",
                Self::REPLAY_WAIT_S
              )
            }
          },
          "required": ["root", "replay"],
          "additionalProperties": false
        }
      },
      {
        "name": "game_attach",
        "description": "Attach to a game that the user started with `--listen`, instead of starting one, and drive it \
          with every other tool. The game's attach.json says how to reach it. Only one game is driven at a time. The \
          answer names the run's level, `development` or `release`, as game_start's does.",
        "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
      },
      {
        "name": "game_detach",
        "description": "Stop driving the attached game and leave it running. The game drops this bridge's unanswered \
          requests and releases every key and button that the bridge's input holds down. A game started by game_start \
          quits instead. The same happens when the bridge's own input ends.",
        "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
      },
      {
        "name": "game_input",
        "description": "Play keyboard and mouse input into the game, as the window would deliver it, and answer once \
          the last step has ended, including a last wait. Steps run in order, after any sent before:\n- press, down \
          and up: a key by its SDL name (`W`, `Grave` opens the console, `Return`, `Escape`, `Space`, `Left Shift`, \
          `Up`). A press holds it for 40 ms.\n- text: typed while the console is open.\n- turn: `dx`, `dy` mouse \
          counts spread over `ms`, 300 by default, with a motion each tick.\n- move: `dx`, `dy` in one event. `x`, \
          `y` also place the pointer.\n- click, mouse_down and mouse_up: at `x`, `y`.\n- drag: from `x`, `y` to \
          `to_x`, `to_y` over `ms`, 300 by default. Drags a panel by its title, or a value field.\n- wheel: `dy` \
          lines.\n- wait: for `ms`.\n\nTo walk, hold the key: down `W`, wait, up `W`. The actor runs at about 2.8 \
          m/s, and a press moves it about 4 cm. To steer, turn before walking or while the key is held: a count is \
          0.0025 rad at the default sensitivity, so `dx` 628 turns 90 degrees right, and a positive `dy` looks down. \
          A move turns the whole count in one frame, which bends a walk; use it for a single jump of the view or to \
          place the pointer. A game_pose on a walking actor moves it at once and stops it; a key still held makes it \
          walk on from standing. The free camera turns the same way while it flies.\n\nSteps without a wait between \
          them arrive in one frame. To hold a button, use mouse_down, wait 50 ms, the moves with waits, then \
          mouse_up; a drag waits by itself. Wait about 100 ms after opening the console before typing.\n\nRefused: \
          waits, presses, turns and drags past 20 s in a call, a count past 100000, a place past 100000 pixels, and a \
          wheel past 1000 lines. Keys held down by this bridge are released when it detaches.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "inputs": {
              "type": "array",
              "description": "Steps, in order",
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
                    "description": "SDL name of the key: press, down, up"
                  },
                  "text": {
                    "type": "string",
                    "maxLength": GameInput::MOST_TEXT_CHARS,
                    "description": "Text to type: text"
                  },
                  "dx": {
                    "type": "number",
                    "minimum": -GameInput::MOST_COUNTS,
                    "maximum": GameInput::MOST_COUNTS,
                    "description": "Mouse counts, positive to the right: turn, move"
                  },
                  "dy": {
                    "type": "number",
                    "minimum": -GameInput::MOST_COUNTS,
                    "maximum": GameInput::MOST_COUNTS,
                    "description": format!(
                      "Mouse counts, positive downwards: turn, move. Wheel lines, positive upwards, at most {} either \
                        way: wheel",
                      GameInput::MOST_WHEEL_LINES
                    )
                  },
                  "x": place("Pointer position in window coordinates: click, mouse_down, mouse_up, the start of a \
                    drag, and move, together with y. Without them, a move leaves the pointer in place"),
                  "y": place("Pointer position in window coordinates: as x"),
                  "to_x": place("End of the drag in window coordinates: drag"),
                  "to_y": place("End of the drag in window coordinates: drag"),
                  "button": {
                    "type": "string",
                    "enum": ["left", "right", "middle"],
                    "description": "Mouse button, left by default: click, mouse_down, mouse_up, drag"
                  },
                  "ms": {
                    "type": "integer",
                    "minimum": 0,
                    "maximum": longest_ms,
                    "description": "Duration in milliseconds: wait, turn and drag; 300 by default for turn and drag. \
                      The sum of all steps has the same bound"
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
        "description": "Run a line in the game's console, as if typed there, and answer its lines. `help` lists the \
          commands. `help <command>` shows how to write one and the values its arguments take (`help draw`, `help \
          view debug`). `help <variable>` shows what a setting takes and its bounds. `settings list <part>` lists the \
          variables, which are the settings by dotted path. A variable alone shows its value, and a value after it \
          sets it, such as `view.shadows.resolution 2048`. A refused line is an error.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "line": {
              "type": "string",
              "maxLength": GameRequestKind::MOST_LINE_CHARS,
              "description": "Console line, such as `noclip` or `settings list shadows`"
            }
          },
          "required": ["line"],
          "additionalProperties": false
        }
      },
      {
        "name": "game_wait",
        "description": "Wait in the game for exactly one goal:\n- `tick`: the loop's latest frame is at that tick.\n- \
          `ticks`: that many ticks have passed since the latest frame when the game took the request.\n- \
          `game_seconds`: that much game time has passed since the latest frame.\n- `log`: a record logged after the \
          game took the request holds the text in its message or target, with the same case.\n- `flow`: the game's \
          flow is `menu`, `loading` or `playing`, as in game_read `status`. To wait for a game started late, pass \
          `console` `start` with `flow` `playing`; for its end, `stop` with `menu`.\n- `level_loaded`: the level, \
          in any case, is shown or kept loaded beside the shown one, with every part resident and settled. To wait \
          for a preload, pass `console` `preload <level>`.\n- `level_active`: the level is shown, with every part \
          resident and settled. `levels` in game_read `status` gives the state of both.\n\nThe answer holds `met`, \
          the `flow`, the tick, time of day and simulation state (`simState`) at that moment, which are null without \
          a game, and the record met. A tick or time goal fails at once when its loop has stopped, or when the game \
          is paused before the goal, by `pause` or by a `step` that ends too early. Every goal fails at `timeout_ms`, \
          and the failure names the state reached.\n\nA log goal sees only the records that the current log levels \
          let through (`log level`), and never the echo of a console line (`xrf_game::console::line`), its own \
          `console` line included. The bridge takes one request at a time, so pass `console` to run a line once the \
          wait is armed, as game_console does (`step 10` with `ticks` 10, `pause` with `log` `Game loop paused`). The \
          line's answer comes with the wait's.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "tick": { "type": "integer", "minimum": 0, "description": "Tick that the loop's latest frame reaches" },
            "ticks": { "type": "integer", "minimum": 0, "description": "Ticks past the latest frame" },
            "game_seconds": { "type": "number", "minimum": 0, "description": "Game seconds past the latest frame" },
            "log": {
              "type": "string",
              "minLength": 1,
              "maxLength": GameWaitUntil::LONGEST_TEXT,
              "description": "Text in a record's message or target, with the same case"
            },
            "flow": {
              "type": "string",
              "enum": ["menu", "loading", "playing"],
              "description": "State of the game: its menu without a game, a load, or a game being played"
            },
            "level_loaded": {
              "type": "string",
              "minLength": 1,
              "maxLength": GameWaitUntil::LONGEST_TEXT,
              "description": "Name of a level, in any case, that is loaded and settled, whether shown or not"
            },
            "level_active": {
              "type": "string",
              "minLength": 1,
              "maxLength": GameWaitUntil::LONGEST_TEXT,
              "description": "Name of a level, in any case, that is shown and settled"
            },
            "timeout_ms": {
              "type": "integer",
              "minimum": 0,
              "maximum": GameWaitRequest::MOST_TIMEOUT_MS,
              "description": "Longest wait in milliseconds; 30000 by default, at most 120000"
            },
            "console": {
              "type": "string",
              "maxLength": GameRequestKind::MOST_LINE_CHARS,
              "description": "Console line to run once the wait is armed"
            }
          },
          "additionalProperties": false
        }
      },
      {
        "name": "game_capture",
        "description": "Write the view's next frame to a PNG file in the game's captures directory. The answer comes \
          once the file is written, so it can be read next. It holds the `path`, the picture's `widthPx` and \
          `heightPx`, the file's `sizeBytes`, and the `metadata` that the PNG carries in its `xrf-game` text chunk: \
          the kind, level, tick, time of day, seed, whether paused or replaying, what the view follows and its \
          camera, the weather cycle, what is drawn and the debug view, the drawn and render sizes, the antialiasing \
          and the version.\n\n`mode` `tools` (the default) is the frame that the window presents, with the \
          developer's readouts, panels, menu bar and what `draw` draws. Use it to read a panel. `clean` is the world \
          alone: no egui or `draw` overlay, no volumes, no outline of the inspected object and no actor marker. A \
          `view debug` view shows in both.\n\nCaptures work while paused, from a free camera and in a replay. While \
          the level loads, a `tools` capture shows the loading view. A capture is refused, with its reason, when no \
          frame is drawn within 10 s or eight captures are still being written.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "mode": {
              "type": "string",
              "enum": ["tools", "clean"],
              "description": "Contents of the picture: `tools` (the default) for the presented frame, `clean` for the \
                world alone"
            }
          },
          "additionalProperties": false
        }
      },
      {
        "name": "game_log",
        "description": "Read the newest records of a game's log from disk: the log of the driven game, or else the \
          newest one, as the answer's first line says. It works while no game runs and after a crash. A record is its \
          first line with its indented further lines, kept or dropped whole. The answer starts with the log's path \
          and a `Mark:`. Pass that mark as `after` to read only what was logged since; the answer then also says when \
          the log is a new game's file.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "lines": {
              "type": "integer",
              "minimum": 1,
              "maximum": GameLogQuery::MOST_LINES,
              "description": "Most lines of records to return; 100 by default, at most 2000. The newest record is \
                always whole"
            },
            "level": {
              "type": "string",
              "enum": ["error", "warn", "info", "debug", "trace"],
              "description": "Least severe level to return; every level by default"
            },
            "match": {
              "type": "string",
              "maxLength": GameLogQuery::LONGEST_MATCH,
              "description": "Text in a record's message or target, ignoring case"
            },
            "after": mark()
          },
          "additionalProperties": false
        }
      },
      {
        "name": "game_errors",
        "description": "List the warnings and errors logged since a game started, read from disk: the log of the \
          driven game, or else the newest one, as the answer's first line says. Each panic comes first and whole, \
          with its backtrace. The rest are grouped by level, target and identical message, errors first, with a count \
          and the first and last time, at most 40 groups. Call it after each step of a check to learn whether \
          anything went wrong, and pass its `Mark:` as `after` to see only what came since.",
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
        "description": "Quit the driven game. A game started by game_start is waited for until it exits. An attached \
          one is asked to quit, as its close button does. To leave an attached game running, use game_detach.",
        "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
      }
    ])
  }

  /// Calls tool `name` with `arguments`; `None` for an unknown tool.
  ///
  /// Names not in the schema are refused first. Game requests are parsed as wire requests, so the bridge and the game
  /// apply the same check (`GameRequestKind::check`). The values of a read or an exposed command are left to the game.
  pub(crate) fn call(
    &self,
    bridge: &mut GameBridge,
    name: &str,
    arguments: &Value,
  ) -> Option<Result<McpToolResult, GameFailure>> {
    if name == McpReadTool::NAME {
      let request: Result<GameRequestKind, GameFailure> = self.read.as_ref()?.create_request(arguments);

      return Some(request.and_then(|kind| bridge.ask(kind)).map(McpToolResult::from));
    }

    let schema: &Value = self.find_schema(name)?;

    if let Err(failure) = McpArguments::check_names(name, schema, arguments) {
      return Some(Err(failure));
    }

    if let Some(exposed) = self.exposed.iter().find(|exposed| exposed.tool == name) {
      return Some(Self::call_exposed(bridge, &exposed.command, arguments));
    }

    let called: Result<String, GameFailure> = match name {
      "game_start" => GameLaunch::of(arguments)
        .map_err(GameFailure::refused)
        .and_then(|launch| bridge.start(&launch)),
      "game_verify_replay" => {
        Self::read_verify(arguments).and_then(|(launch, within)| bridge.verify_replay(&launch, within))
      }
      "game_attach" => bridge.attach(),
      "game_detach" => bridge.detach(),
      "game_input" => Self::read_request("input", arguments).and_then(|kind| bridge.ask(kind)),
      "game_console" => Self::read_request("console", arguments).and_then(|kind| bridge.ask(kind)),
      "game_wait" => Self::read_wait(arguments).and_then(|kind| bridge.ask(kind)),
      "game_capture" => Self::read_request("capture", arguments).and_then(|kind| bridge.ask(kind)),
      "game_log" => GameLogQuery::of(arguments)
        .map_err(GameFailure::refused)
        .and_then(|query| bridge.read_log(&query)),
      "game_errors" => GameLogQuery::read_mark(arguments)
        .map_err(GameFailure::refused)
        .and_then(|after| bridge.read_errors(after.as_ref())),
      "game_quit" => bridge.quit(),
      _ => return None,
    };

    Some(called.map(McpToolResult::from))
  }

  /// Calls the console command `command` with `arguments` as its values.
  fn call_exposed(bridge: &mut GameBridge, command: &str, arguments: &Value) -> Result<McpToolResult, GameFailure> {
    let result: Option<Value> = bridge.ask_result(GameRequestKind::Command {
      name: String::from(command),
      values: arguments.clone(),
    })?;
    let answered: GameConsoleResult = result
      .map(serde_json::from_value)
      .transpose()
      .map_err(|error| GameFailure::Game(format!("the game answered no console result: {error}")))?
      .unwrap_or_default();

    Ok(McpToolResult {
      text: answered.lines.join("\n"),
      structured: answered.value,
    })
  }

  /// Parses `arguments` as a wire request of `kind`.
  fn read_request(kind: &str, arguments: &Value) -> Result<GameRequestKind, GameFailure> {
    let mut line: Map<String, Value> = arguments.as_object().cloned().unwrap_or_default();

    line.insert(String::from("kind"), Value::from(kind));

    serde_json::from_value(Value::Object(line))
      .map_err(|error| GameFailure::refused(format!("the arguments do not read: {error}")))
  }

  /// Parses `game_verify_replay` arguments into the start and its time limit.
  ///
  /// The replay is headless unless `headless` is false. Only this tool reads `headless`, so no other can request it.
  pub(crate) fn read_verify(arguments: &Value) -> Result<(GameLaunch, Duration), GameFailure> {
    let mut line: Map<String, Value> = arguments.as_object().cloned().unwrap_or_default();
    let is_headless: bool = match line.remove("headless") {
      None => true,
      Some(headless) => headless
        .as_bool()
        .ok_or_else(|| GameFailure::refused("'headless' must be true or false"))?,
    };
    let seconds: u64 = match line.remove("timeout_s") {
      None => Self::REPLAY_WAIT_S,
      Some(seconds) => seconds
        .as_u64()
        .filter(|seconds| (1..=Self::MOST_REPLAY_WAIT_S).contains(seconds))
        .ok_or_else(|| {
          GameFailure::refused(format!(
            "'timeout_s' must be a whole number from 1 to {}",
            Self::MOST_REPLAY_WAIT_S
          ))
        })?,
    };
    let launch: GameLaunch = GameLaunch {
      is_headless,
      ..GameLaunch::of(&Value::Object(line)).map_err(GameFailure::refused)?
    };

    Ok((launch, Duration::from_secs(seconds)))
  }

  /// Parses `game_wait` arguments into a wait request, refusing any number of goals but one.
  fn read_wait(arguments: &Value) -> Result<GameRequestKind, GameFailure> {
    let named: Vec<WaitGoal> = Self::WAIT_GOALS
      .into_iter()
      .filter(|goal| arguments.get(goal.argument).is_some())
      .collect();
    let [WaitGoal { argument, field }] = <[WaitGoal; 1]>::try_from(named).map_err(|named| {
      GameFailure::refused(format!(
        "name exactly one of 'tick', 'ticks', 'game_seconds', 'log', 'flow', 'level_loaded' or 'level_active' to \
         wait for, not {}",
        named.len()
      ))
    })?;
    let mut line: Map<String, Value> = arguments.as_object().cloned().unwrap_or_default();

    // The wire takes the goal's name as `goal` and its value under the goal's own field.
    if let Some(value) = line.remove(argument) {
      line.insert(String::from(field), value);
    }

    line.insert(String::from("goal"), Value::from(argument));

    Self::read_request("wait", &Value::Object(line))
  }
}

/// Goal of `game_wait`.
struct WaitGoal {
  /// Argument naming the goal, also its name on the wire.
  argument: &'static str,
  /// Wire field of its value.
  field: &'static str,
}
