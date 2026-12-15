use std::sync::LazyLock;
use std::time::Duration;

use serde_json::{Map, Value, json};
use xrf_game_wire::{
  GameAvailability, GameConsoleCommandDescription, GameConsoleResult, GameDescriptionDigest, GameInput, GameLaunch,
  GameReadSubject, GameRequestKind, GameWaitRequest, GameWaitUntil,
};

use crate::bridge::game_bridge::GameBridge;
use crate::bridge::game_described::GameDescribed;
use crate::bridge::game_failure::GameFailure;
use crate::bridge::log::game_log_mark::GameLogMark;
use crate::bridge::log::game_log_query::GameLogQuery;
use crate::server::mcp_exposed_tool::McpExposedTool;
use crate::server::mcp_tool_result::McpToolResult;

/// Bridge tools: names, agent descriptions, argument schemas and bridge calls. The bridge's own tools are written here;
/// each command a game's description exposes (its `exposure`, a call the bridge names `game_<call>`) and the run's
/// level runs is one more, written from what the description says of it and called as a `command` request with its
/// arguments as the command's values, answered with its lines as text and its typed answer as structured content. A
/// list is made from one description at one level, and made anew once a game describes itself otherwise or tells
/// another level.
pub(crate) struct McpTools {
  /// Every tool `tools/list` answers: the bridge's own, then the exposed commands' in the description's order.
  listed: Value,
  /// The exposed commands' tools, in the order listed.
  exposed: Vec<McpExposedTool>,
  /// The digest of the description listed from; `None` where the bridge lists its own tools alone.
  digest: Option<GameDescriptionDigest>,
  /// Whether it lists for a development run, every exposed command, or for a release one, those available in it.
  is_development: bool,
}

impl McpTools {
  /// Time a verified replay gets to end unless the call says, a windowed first run's shader compile included.
  pub(crate) const REPLAY_WAIT_S: u64 = 600;

  /// Longest time a verified replay may be given to end.
  pub(crate) const MOST_REPLAY_WAIT_S: u64 = 3_600;

  /// The goals `game_wait` takes, exactly one per call: each argument's name and the wire's field for its value.
  const WAIT_GOALS: [WaitGoal; 5] = [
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
  ];

  /// Creates the list of the bridge's own tools and one per command `described` exposes, in its order, named for its
  /// call (`name_exposed`): every one for a development run (`is_development`), only those available in a release run
  /// otherwise, a call to one left out being unknown; its own tools alone where no game described itself. An exposure
  /// whose tool is listed already is left out, logged.
  pub(crate) fn new(described: Option<&GameDescribed>, is_development: bool) -> Self {
    static OWN: LazyLock<Value> = LazyLock::new(McpTools::create_own);

    let mut tools: Vec<Value> = OWN.as_array().cloned().unwrap_or_default();
    let mut exposed: Vec<McpExposedTool> = Vec::new();

    if let Some(described) = described {
      Self::enumerate_start(&mut tools, described);
    }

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
      exposed,
      digest: described.map(|described| described.digest),
      is_development,
    }
  }

  /// Lists every tool for `tools/list`.
  pub(crate) fn list(&self) -> &Value {
    &self.listed
  }

  /// The digest of the description listed from; `None` where the bridge lists its own tools alone.
  pub(crate) fn get_digest(&self) -> Option<GameDescriptionDigest> {
    self.digest
  }

  /// Whether it lists for a development run.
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

  /// The tool's name for exposed call `call`, the bridge's prefix before it, as every tool of the bridge's is named
  /// (`game_pose` for `pose`).
  fn name_exposed(call: &str) -> String {
    format!("game_{call}")
  }

  /// Lists in `game_start`'s schema, for each property named for an argument the `start` verb `described` takes of a
  /// list (`difficulty`), that list as its enum, so its values are the game's and none the bridge's. Where no game
  /// described itself, or its `start` lists none, the property stays the bounded text the game judges.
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

  /// Creates `command`'s tool, named `tool`, from what the game describes of it: its description the command's help
  /// line (its whole name, usage and what it does, as `help` writes it), its input schema its arguments' and, for a
  /// command answering a typed value, its output schema that answer's.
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
        "description": "A preset of the game's own in place of the settings file's, as `high`"
      })
    };
    let save_every = || {
      json!({
        "type": "integer",
        "minimum": 1,
        "maximum": GameLaunch::MOST_SAVE_EVERY,
        "description": "Every so many ticks of the replay, save its state in memory and load it back in place, as a \
          heavy check of saving: a load that does not put back the state saved stops the game (exit code 1), its \
          save kept beside the recording, and the replay's digests after each load tell whether the loaded game \
          steps on as the saved one; not with `record`. None unless given"
      })
    };
    let sets = || {
      json!({
        "type": "array",
        "maxItems": GameLaunch::MOST_SETS,
        "items": { "type": "string", "maxLength": GameLaunch::LONGEST_SET },
        "description": "Settings for this run, each `path=value`, as `window.mode=windowed`; never written back"
      })
    };
    // A windowed verify's own option, refused beside a headless one.
    let windowed = |mut schema: Value| {
      let described: String = format!(
        "{}; only with `headless` false",
        schema["description"].as_str().unwrap_or_default()
      );

      schema["description"] = Value::from(described);

      schema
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
        "description": "Start the native game on an X-Ray game tree and wait until it stands ready, up to 300 s: with \
          `spawn` a new game starts from that spawn at once and is ready once its level shows, with `load` the game \
          opens from that save file alike; without either the game opens on its menu, and game_console `start <spawn>` \
          starts one later. A first run compiles shaders for a while, and a game not ready by then is stopped. One \
          game at a time. The answer names the run's level, `development` or `release`: a release run refuses the \
          development commands and options and lists no tool for them. Unset, each option is the game's default: the \
          player walks (`mode` `walk`), a new seed is made from the clock and logged, the game runs, the settings \
          file's preset and values hold, the build's level holds, and the window's keyboard and mouse play. Pass \
          `window_input` `off` when testing, checking, measuring or capturing: input reaching the focused window has moved the player in earlier runs, and off only this bridge's input plays. \
          Leave it on when the user asked for help in a game they play or will test after your setup, or hand it back \
          once the scene is set with game_console `window_input on`. A person at the machine can take the input back \
          with Ctrl+Shift+F10, after which the pose may move; game_read `status` tells whether it plays \
          (`windowInput`). The window is drawn while covered, or minimised on macOS, so loads settle and game_capture \
          answers wherever it is, at the background frame rate; pass `draw_hidden` false only for a run a person \
          watches as a player would. Contradictions (`replay` with `load`, `spawn`, `mode`, `seed` or `difficulty`, \
          which a replay takes from its recording, or with `record` naming the same file; `load` with `spawn`, `seed` \
          or `difficulty`, which the save names; `seed`, `difficulty`, `record` or `paused` with no `spawn`, `load` \
          or `replay`; `fast_forward` without `replay`) and values past their bounds are refused before a game \
          starts. To check a recording replays to \
          its digests, game_verify_replay does it in one call.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "root": path("The game tree's root directory: an installation, volumes or gamedata"),
            "spawn": {
              "type": "string",
              "minLength": 1,
              "maxLength": GameLaunch::LONGEST_NAME,
              "description": "The spawn a new game starts from at once, by name under the tree's `spawns`, as `all`; \
                its actor's level is the level shown"
            },
            "load": path("A save file the game opens from at once, its spawn and seed its own; with `record`, the \
              recording starts from it"),
            "mode": {
              "type": "string",
              "enum": ["fly", "walk"],
              "description": "How the player moves: `walk` on foot over the level's collision (the default) or `fly`; \
                a development option, which a release run refuses"
            },
            "seed": {
              "type": "integer",
              "minimum": 0,
              "maximum": GameLaunch::MOST_SEED,
              "description": "The new game's seed, the same seed starting the same game; from the clock unless given"
            },
            "difficulty": {
              "type": "string",
              "minLength": 1,
              "maxLength": GameLaunch::LONGEST_NAME,
              "description": "The difficulty the new game is played at, one the game lists for its `start`; the \
                game's own unless given. A save keeps it, and game_console `rules difficulty <difficulty>` changes a \
                running game's"
            },
            "replay": path("A recording to step again on this tree, its spawn, seed and mode its own"),
            "record": path("A file to record the session to, made anew; beside `replay`, the replay recorded again \
              to its end with this build's state digests"),
            "paused": {
              "type": "boolean",
              "description": "Start held at the first tick, drawing on, until `pause off` or `step`; false unless \
                given; a development option, which a release run refuses"
            },
            "fast_forward": {
              "type": "boolean",
              "description": "Step the replay's ticks back to back rather than each at its instant, to reach a \
                recorded moment in seconds; the game then plays on at its rate. Its ticks play no sound and flash \
                no shot, since many pass in one frame. False unless given"
            },
            "save_every": save_every(),
            "preset": preset(),
            "set": sets(),
            "window_input": {
              "type": "string",
              "enum": ["on", "off"],
              "description": "Whether the window's keyboard and mouse play: `on` unless given; `off` for tests, \
                checks, measurements and captures"
            },
            "draw_hidden": {
              "type": "boolean",
              "description": "Whether the window's frames are drawn while it is covered, or minimised on macOS, \
                presenting nothing, so loads settle and captures answer wherever it is: true unless given; false \
                draws nothing hidden, as a player's run does"
            },
            "development": {
              "type": "boolean",
              "description": "Whether the run is a development one, running the development commands and options \
                and offering their tools (`--development`), or a release one refusing them (`--no-development`): \
                false checks a true release run, true runs a release build as a development one. The build's own \
                level unless given: development in a dev build, release in a release one"
            }
          },
          "required": ["root"],
          "additionalProperties": false
        }
      },
      {
        "name": "game_verify_replay",
        "description": "Check that a recording replays on this build: run the game on it fast-forwarded, wait for \
          the game to exit at the recording's end and answer its verdict with the seconds taken and the log's lines \
          about the replay: passed (every state digest matched, exit code 0), or a failed call opening `The replay \
          parted from its recording` (exit code 2), the tick it parted by among the lines. The game runs headless \
          unless `headless` is false: no window, renderer, audio, settings or control endpoint, so no shaders to \
          compile and the quickest verdict. Keep that default for every check of a recording. `headless` false runs \
          it windowed with window input off, as game_start does, only to check the windowed replay path, such as a \
          level change's load or the presentation following the replay; `preset` and `set` go with it alone. With \
          `record`, the replay is recorded again to that file with this build's digests and passes however they \
          moved: how a recording is kept once a change moved the state on purpose. With `save_every`, the replay \
          saves and loads its state back every so many ticks and must still pass. A game that ends otherwise, or not \
          within `timeout_s`, fails with its log's errors. Refused while a game is driven; no game is left driven \
          after.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "root": path("The game tree's root directory: an installation, volumes or gamedata"),
            "replay": path("The recording to verify, its spawn, seed and mode its own"),
            "record": path("A file to record the replay again to, made anew, with this build's state digests; not \
              the replayed file"),
            "save_every": save_every(),
            "headless": {
              "type": "boolean",
              "description": "Whether the game replays with no window, renderer, audio, settings or control \
                endpoint, the check to use: true unless given; false runs it windowed, to check the windowed replay \
                path"
            },
            "preset": windowed(preset()),
            "set": windowed(sets()),
            "timeout_s": {
              "type": "integer",
              "minimum": 1,
              "maximum": Self::MOST_REPLAY_WAIT_S,
              "description": format!(
                "How long the game may take to end, its load included and a windowed first run's shader \
                 compile: {} s unless given",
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
        "description": "Attach to a game the user started by hand with `--listen`, instead of starting one, and \
          drive it with every other tool. Reads how from the game's attach.json; one game at a time. The answer \
          names the run's level, `development` or `release`, as game_start's does.",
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
          only these, `windowInput`, `drawHidden` and `development`; then level, tick, time of day and factor, the \
          actor's camera, `view` (`actor` or `free`) and `freeCamera` while one flies, A-Life's counts, whether a \
          replay plays, `windowInput` `on` or `off`, `drawHidden`: whether the window is drawn while covered, or \
          minimised on macOS, so captures answer then, `development`: whether the run is a development one \
          (`--development`), running the development commands, `drawn`: what `draw` draws into the view, `debugView`: the picture \
          `view debug` shows, `off` for the normal one, `simState`: `kind` `running`, `paused` or `stepping`, \
          `pauseReasons` the names of the reasons that pause it (`developer`, `menu`), `untilTick` the tick a step \
          holds still at, `seed`, `weatherCycle`, `gameElapsedMs` (as of the latest frame), `tools`: `isOn` (tools mode), `panels` \
          open, `inspectedId` the object the open inspector shows, `isDrawerOpen`, `recording`: `recordPath` and \
          `replayPath`, `movement`: the player's as of the loop's latest frame, `mode` `walk` or `fly`, `isNoclip`, \
          `stance` (`standing`, `crouching`, `crouchingLow`) and `gait` (`walk`, `run`, `sprint`, `crouch`) and \
          `isOnGround` while walking (null in flight), `speedMPerS` the feet's distance between the last two frames \
          over the ticks between them (null with `speedAbsent` where it cannot be told), `held` the movement actions \
          the loop holds; null with `movementAbsent` before the first frame, `memory`: the readout's bytes, the \
          process's own commit and private working set, the GPU's memory used against its budget, and the bytes the \
          renderer allocated and the buffers and textures it holds (`rendererResources`), `loop`: what the \
          loop's ticks cost, `spans` (`tick` with its sleep left out, `step`, each system in it, `frame`) each with \
          its `lastUs`, and its `meanUs` and `worstUs` over the last `windowTicks` (a second), the `lateness` of a \
          tick's start after its due time, and `lateTicks` begun more than `tickLengthUs` late), `main`: what the main \
          thread's work costs, `spans` (`iteration` with its wait for events left out, then its `events`, `flow`, \
          `console`, `layers update`, `draw`) and `builds` (the overlay's `build`, its `game side`, `egui \
          run`, `tessellation`) each with `lastUs`, `meanUs`, `worstUs` over the last second, and `wakeupsPerS` and \
          `buildsPerS`), `alife` (status, last update, the online objects and squads nearest the player), `events` \
          (A-Life's events the game keeps, the last 5000 at most, as the A-Life panel's Events and `alife events` show \
          them: those told after `after_tick` (all unless given), the newest first, each with its `tick`, `objectId`, \
          `kind` (`switched`, with `direction` `online` or `offline`); `dropped` how many the history let go since the \
          game began, `oldestTick` and `newestTick` of all it keeps (null while empty), `moreMatched` past `rows`; \
          poll with `after_tick` the last `newestTick`), `object` (one record by id, as `inspect` takes it), `find` \
          (the objects whose name, section, class or story id holds `text`, ignoring case, or whose id it is, on any \
          level, online or not: those on the actor's level nearest it first with `distanceM`, then the rest in id \
          order, `moreMatched` past `rows`), `frame` (the frame times summed, the frame report's sections), `weather` \
          (cycle, effect, offered lists, the view's report and its mix) or `sound` (heard or why not, listener, voices \
          loudest first, music, mixer, acoustics). Positions in engine space. Every number names its unit or is a \
          count, an id or a ratio. A value not known is `null` and present, a list is always present, and why something is \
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
                "enum": ["times", "phases", "groups", "passes", "sizes", "counts", "memory", "graph", "intervals"]
              },
              "description": "frame: the sections answered, all but groups, graph and intervals unless given; \
                intervals lists each present interval of the seconds asked, oldest first"
            },
            "seconds": {
              "type": "number",
              "exclusiveMinimum": 0,
              "maximum": GameReadSubject::MOST_SECONDS,
              "description": "frame: how far back the frame times are summed and listed, 5 unless given, 10 at most"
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
          draw`, `help view debug`); `help <variable>` says what a setting takes and the bounds it is held to. \
          `settings list <part>` lists the variables (the settings, by dotted path); a variable alone shows it, with \
          a value sets it, as `view.shadows.resolution 2048`. A refused line is an error.",
        "inputSchema": {
          "type": "object",
          "properties": {
            "line": {
              "type": "string",
              "maxLength": GameRequestKind::MOST_LINE_CHARS,
              "description": "The line, as `noclip` or `settings list shadows`"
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
          levels standing (`log level`), and never a console line's own echo (`xrf_game::console::line`), its own \
          `console` line's or another's: only what the game logs otherwise meets it. The bridge takes one request at \
          a time, so pass `console` to run a line once the wait is armed, as `game_console` runs it (`step 10` with \
          `ticks` 10, `pause` with `log` `Game loop paused`); its answer comes with the wait's.",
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
        "description": "Write the view's next frame to a PNG file in the game's captures directory and answer once the \
          file is written, so it can be read next: `path`, the picture's `widthPx` and `heightPx`, the file's \
          `sizeBytes`, and the `metadata` the PNG carries in its `xrf-game` text chunk (the kind, level, tick, time \
          of day, seed, whether paused or replaying, what the view follows and the camera it was drawn through, \
          the weather cycle, what is drawn and the debug view, the drawn and render sizes, the antialiasing, the \
          version). `mode` `tools` (the default) is the frame the window presents, the developer's readouts, \
          panels, menu bar and what `draw` draws included: how a panel is read. `clean` is the world alone, drawn \
          again by the renderer's screenshot with no egui overlay, no `draw` overlay, no volumes, no outline of the \
          inspected object and no actor marker; a `view debug` view shows in both. Written off the game's main thread; \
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
  /// (`GameRequestKind::check`). An exposed command's arguments are its values, the game's to judge, and it answers
  /// its lines as text and its typed answer, where it declares one, as structured content.
  pub(crate) fn call(
    &self,
    bridge: &mut GameBridge,
    name: &str,
    arguments: &Value,
  ) -> Option<Result<McpToolResult, GameFailure>> {
    let schema: &Value = self.find_schema(name)?;

    if let Err(failure) = Self::check_names(name, schema, arguments) {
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
      "game_read" => Self::read_request("read", arguments).and_then(|kind| bridge.ask(kind)),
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

  /// Calls the command named `command` by its whole name with `arguments`, its values, answering its lines as text and
  /// its typed answer as structured content; the game refuses values its signature refuses.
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

  /// Parses `game_verify_replay` arguments: a replay start without `headless` and `timeout_s`, headless unless it is
  /// false, and that bound, by default [`Self::REPLAY_WAIT_S`]. The start reads `headless` here alone, so no other
  /// tool's arguments can ask for it.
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

  /// Parses `game_wait` arguments as the wire reads a wait: exactly one goal, named by its argument, with a timeout and
  /// an optional console line run once armed; refuses none or several goals before the wire reads the rest.
  fn read_wait(arguments: &Value) -> Result<GameRequestKind, GameFailure> {
    let named: Vec<WaitGoal> = Self::WAIT_GOALS
      .into_iter()
      .filter(|goal| arguments.get(goal.argument).is_some())
      .collect();
    let [WaitGoal { argument, field }] = <[WaitGoal; 1]>::try_from(named).map_err(|named| {
      GameFailure::refused(format!(
        "name exactly one of 'tick', 'ticks', 'game_seconds', 'log' or 'flow' to wait for, not {}",
        named.len()
      ))
    })?;
    let mut line: Map<String, Value> = arguments.as_object().cloned().unwrap_or_default();

    // The wire names the goal by `goal`, as the argument is named, its value beside it under the goal's own field.
    if let Some(value) = line.remove(argument) {
      line.insert(String::from(field), value);
    }

    line.insert(String::from("goal"), Value::from(argument));

    Self::read_request("wait", &Value::Object(line))
  }
}

/// A goal `game_wait` takes.
struct WaitGoal {
  /// The argument naming it, which is also the wire's name for it.
  argument: &'static str,
  /// The wire's field for its value.
  field: &'static str,
}
