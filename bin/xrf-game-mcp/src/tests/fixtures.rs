use std::fs;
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

  let _ = fs::remove_dir_all(&directory);
  fs::create_dir_all(&directory).expect("the directory is made");

  directory
}

/// Formats the game logger's line for a `level` record by `target` saying `text`, `second` seconds into a day.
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

/// Exited process whose handle is kept, so Windows does not reuse its id meanwhile: this test executable listing its
/// tests.
pub(crate) struct ExitedProcess {
  /// Exited process, whose handle blocks id reuse.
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

/// `camera pose` as the game describes it, exposed as the call `pose`, the bridge's `game_pose`: held to the game's
/// pinned description by `holds_the_pose_it_lists_from_as_the_game_describes_it`.
pub(crate) fn describe_pose() -> GameConsoleCommandDescription {
  let described: Value = json!({
    "name": "camera pose",
    "about": "stands the actor at x y z in metres in engine space, looking at the target or as the view faces, as a \
      recorded command answered at the tick taking it, at once while paused (taken once the game steps) and \
      refused in a replay, a walking actor moved there and stopped; with free, the free camera instead, at once, \
      the actor standing where it was; with fade, the view black across the jump until it is drawn whole, at \
      most 1 s",
    "availability": "development",
    "usage": "<x> <y> <z> [<tx> <ty> <tz>] [free] [fade]",
    "input": {
      "additionalProperties": false,
      "properties": {
        "fade": {
          "description": "The view black across the jump until the renderer reports the place drawn whole, at most 1 s, then \
            fading back; drawn as a cut however short. False unless given",
          "type": "boolean"
        },
        "free": {
          "description": "The free camera stands there instead of the actor, which stands where it was: started where none \
            flies, as `camera free on` starts it, and taken at once, while paused and in a replay too, sending \
            the loop nothing. Streaming, the sound's listener and a pick follow it; A-Life's switch stays with \
            the actor, so objects beyond its offline distance from the actor are not drawn; `camera free off` \
            puts the view back on the actor. False unless given",
          "type": "boolean"
        },
        "position": {
          "description": "Where the camera stands, x y z in metres in engine space",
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
          "description": "The point it looks at, x y z in metres in engine space; as the view faces unless given",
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
          "description": "Whether the free camera stands there rather than the actor",
          "type": "boolean"
        },
        "position": {
          "description": "Where the camera stands, x y z in metres in engine space",
          "items": {
            "type": "number"
          },
          "maxItems": 3,
          "minItems": 3,
          "type": "array"
        },
        "taken": {
          "description": "The tick that took the actor's pose, before that tick's step, to wait on with game_wait's `tick`; \
            null for the free camera, taken at once, and while paused, where the next step takes it",
          "minimum": 0,
          "type": ["integer", "null"]
        },
        "target": {
          "description": "The point it looks at, x y z in metres in engine space; null where it faces as the view faced",
          "items": {
            "type": "number"
          },
          "maxItems": 3,
          "minItems": 3,
          "type": ["array", "null"]
        },
        "view": {
          "description": "What the view follows once stood: `actor` or `free`",
          "type": "string"
        }
      },
      "required": ["position", "target", "free", "taken", "view"],
      "type": "object"
    }
  });

  serde_json::from_value(described).expect("a command's description")
}

/// The `start` verb as the game describes its arguments, with none of its options: held to the game's pinned
/// description by `holds_the_start_it_enumerates_from_as_the_game_describes_it`.
pub(crate) fn describe_start() -> GameLaunchVerbDescription {
  let described: Value = json!({
    "name": "start",
    "about": "Starts a new game from a spawn at once, as the console's `start` does",
    "arguments": [
      {
        "name": "spawn",
        "help": "Spawn to start a new game from (`all` for `spawns\\all.spawn`), by name; the level is the one its actor \
          stands on",
        "value_name": "SPAWN",
        "possible_values": [],
        "default": null,
        "flag": false,
        "required": true,
        "availability": "release"
      },
      {
        "name": "seed",
        "help": "Simulation seed, so the same seed starts the same game; without it a new one is made and logged",
        "value_name": "SEED",
        "possible_values": [],
        "default": null,
        "flag": false,
        "required": false,
        "availability": "release"
      },
      {
        "name": "difficulty",
        "help": "Difficulty the new game is played at, which its saves keep; stalker unless named",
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

/// The description the game's tests pin, as `xrf-game help --json` prints it.
pub(crate) fn read_pinned_description() -> GameDescription {
  let path: PathBuf =
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../xrf-game/src/tests/snapshots/game_description.json");

  serde_json::from_slice(&fs::read(path).expect("the game's pinned description")).expect("a description")
}

/// A game's description holding `commands`, of its command line the `start` verb's arguments alone, and the reads the
/// game's pinned description holds.
pub(crate) fn describe(commands: Vec<GameConsoleCommandDescription>) -> GameDescription {
  GameDescription::new(
    GameLaunchDescription {
      options: Vec::new(),
      verbs: vec![describe_start()],
    },
    GameConsoleDescription { commands },
    read_pinned_description().reads,
  )
}
