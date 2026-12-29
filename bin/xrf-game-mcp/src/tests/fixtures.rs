use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use log::{Level, Record};
use serde_json::{Value, json};
use xrf_game_wire::{
  GameConsoleCommandDescription, GameConsoleDescription, GameDescription, GameLaunchDescription,
  GameLaunchVerbDescription,
};
use xrf_logging::{LogLayout, LogTimestamp};

/// Creates an empty temporary directory named for `name` and this test process.
pub(crate) fn create_directory(name: &str) -> PathBuf {
  let directory: PathBuf = std::env::temp_dir().join(format!("xrf-game-mcp-{name}-{}", std::process::id()));

  let _ = xrf_fs::remove_dir_all(&directory);
  xrf_fs::create_dir_all(&directory).expect("the directory is made");

  directory
}

/// Formats a game log line of `level`, `target` and `text`, `second` seconds into a day.
pub(crate) fn create_line(second: u64, level: Level, target: &str, text: &str) -> String {
  LogLayout::format_line(
    &Record::builder()
      .level(level)
      .target(target)
      .args(format_args!("{text}"))
      .build(),
    &LogTimestamp::of_unix_millis(1_795_910_400_000 + second * 1_000),
  )
}

/// Exited process whose handle is kept, so Windows does not reuse its id.
pub(crate) struct ExitedProcess {
  /// Process handle, which blocks id reuse.
  child: Child,
}

impl ExitedProcess {
  /// Runs this test executable listing its tests and waits for exit.
  pub(crate) fn run() -> Self {
    let mut child: Child = Command::new(std::env::current_exe().expect("this executable"))
      .arg("--list")
      .stdout(Stdio::null())
      .stderr(Stdio::null())
      .spawn()
      .expect("started");

    child.wait().expect("exited");

    Self { child }
  }

  /// Returns the process id.
  pub(crate) fn get_id(&self) -> u32 {
    self.child.id()
  }
}

/// Returns `camera pose` as the game's pinned description holds it, exposed as `game_pose`.
pub(crate) fn describe_pose() -> GameConsoleCommandDescription {
  let described: Value = json!({
    "name": "camera pose",
    "about": "places the actor at x y z, in metres in engine space, facing the target or as the view faces. A walking \
      actor stops there. The move is a recorded command: it answers at the tick that takes it, or at once while \
      paused, before the next step takes it. A replay refuses it. With free, places the free camera instead, at \
      once, and the actor does not move. With fade, the view stays black until the place is drawn whole, for at \
      most 1 s",
    "availability": "development",
    "usage": "<x> <y> <z> [<tx> <ty> <tz>] [free] [fade]",
    "input": {
      "additionalProperties": false,
      "properties": {
        "fade": {
          "description": "Keeps the view black until the renderer reports the place drawn whole, for at most 1 s, \
            then fades back in. The jump is drawn as a cut even over a short distance. False by default",
          "type": "boolean"
        },
        "free": {
          "description": "Places the free camera instead of the actor, starting it as `camera free on` does if \
            needed. It moves at once, even while paused or in a replay, and sends the loop nothing. Streaming, the \
            sound's listener and picking follow the free camera. A-Life still switches objects by the actor, so \
            objects beyond its offline distance from the actor are not drawn. `camera free off` returns the view to \
            the actor. False by default",
          "type": "boolean"
        },
        "position": {
          "description": "Position of the camera: x y z, in metres in engine space",
          "items": {
            "maximum": 100000.0,
            "minimum": -100000.0,
            "type": "number"
          },
          "maxItems": 3,
          "minItems": 3,
          "type": "array"
        },
        "target": {
          "description": "Point the camera looks at: x y z, in metres in engine space; the view's direction is kept \
            by default",
          "items": {
            "maximum": 100000.0,
            "minimum": -100000.0,
            "type": "number"
          },
          "maxItems": 3,
          "minItems": 3,
          "type": "array"
        }
      },
      "required": ["position"],
      "type": "object"
    },
    "exposure": "pose",
    "answer": {
      "additionalProperties": false,
      "properties": {
        "free": {
          "description": "Whether the free camera was placed instead of the actor",
          "type": "boolean"
        },
        "position": {
          "description": "Position of the camera: x y z, in metres in engine space",
          "items": {
            "type": "number"
          },
          "maxItems": 3,
          "minItems": 3,
          "type": "array"
        },
        "taken": {
          "description": "Tick that took the actor's pose, before its step; wait for it with game_wait's `tick`. Null \
            for the free camera, which moves at once, and while paused, when the next step takes the pose",
          "minimum": 0,
          "type": ["integer", "null"]
        },
        "target": {
          "description": "Point the camera looks at: x y z, in metres in engine space; null when the view's direction \
            was kept",
          "items": {
            "type": "number"
          },
          "maxItems": 3,
          "minItems": 3,
          "type": ["array", "null"]
        },
        "view": {
          "description": "Camera the view now follows: `actor` or `free`",
          "type": "string"
        }
      },
      "required": ["position", "target", "free", "taken", "view"],
      "type": "object"
    }
  });

  serde_json::from_value(described).expect("a command's description")
}

/// Returns the `start` verb with its arguments as the game's pinned description holds them, without its options.
pub(crate) fn describe_start() -> GameLaunchVerbDescription {
  let described: Value = json!({
    "name": "start",
    "about": "Starts a new game from a spawn without opening the menu, as the console's `start` does",
    "arguments": [
      {
        "name": "spawn",
        "help": "Name of the spawn to start from, such as `all` for `spawns\\all.spawn`. The game starts on the level \
          that the actor is placed on. Without one, it is the new game's own, `all` by default",
        "value_name": "SPAWN",
        "possible_values": [],
        "default": null,
        "flag": false,
        "required": false,
        "availability": "release"
      },
      {
        "name": "seed",
        "help": "Simulation seed. The same seed starts the same game; without one, a new seed is made and logged",
        "value_name": "SEED",
        "possible_values": [],
        "default": null,
        "flag": false,
        "required": false,
        "availability": "release"
      },
      {
        "name": "difficulty",
        "help": "Difficulty of the new game, kept in its saves. Without one, it is the new game's own, stalker by default",
        "value_name": "DIFFICULTY",
        "possible_values": ["novice", "stalker", "veteran", "master"],
        "default": null,
        "flag": false,
        "required": false,
        "availability": "release"
      }
    ],
    "options": []
  });

  serde_json::from_value(described).expect("a verb's description")
}

/// Reads the description the game's tests pin, as `xrf-game help --json` prints it.
pub(crate) fn read_pinned_description() -> GameDescription {
  let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/xrf-docs/descriptions/game.json");

  serde_json::from_slice(&xrf_fs::read(path).expect("the game's pinned description")).expect("a description")
}

/// Creates a description with `commands`, the `start` verb's arguments and the pinned description's reads.
pub(crate) fn describe(commands: Vec<GameConsoleCommandDescription>) -> GameDescription {
  GameDescription {
    launch: GameLaunchDescription {
      options: Vec::new(),
      verbs: vec![describe_start()],
    },
    console: GameConsoleDescription { commands },
    reads: read_pinned_description().reads,
    ..GameDescription::default()
  }
}
