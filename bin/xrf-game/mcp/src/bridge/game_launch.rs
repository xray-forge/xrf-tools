use serde::Deserialize;
use serde_json::Value;

use crate::bridge::game_launch_mode::GameLaunchMode;
use crate::bridge::game_launch_window_input::GameLaunchWindowInput;

/// `game_start` options, one field per game command-line option the bridge may pass: tree `root`, `level`, movement
/// mode, seed, replay or record file, start paused, preset, run settings and window input. Unset fields keep the game's
/// defaults: flying, a clock seed, running, the settings file, and window input on. Values are bounded and
/// contradictions refused before any process starts (`check`); the game starts with an argument list, never a shell
/// (`create_command_line`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameLaunch {
  /// Game tree root folder.
  pub root: String,
  /// Level name; `None` only for replays, which use their recording's level.
  pub level: Option<String>,
  /// Movement mode; flying when unset.
  pub mode: Option<GameLaunchMode>,
  /// New game seed; from the clock when unset.
  pub seed: Option<u64>,
  /// Recording to replay, supplying level, seed and mode.
  pub replay: Option<String>,
  /// File to record the session to, overwritten.
  pub record: Option<String>,
  /// Whether the game starts held at its first tick.
  #[serde(default, rename = "paused")]
  pub is_paused: bool,
  /// Game preset replacing the settings file's.
  pub preset: Option<String>,
  /// Run settings as `path=value`, applied in order over the settings file.
  #[serde(default, rename = "set")]
  pub sets: Vec<String>,
  /// Whether window input plays; on when unset.
  pub window_input: Option<GameLaunchWindowInput>,
}

impl GameLaunch {
  /// Maximum path length in characters for root, replay and record.
  pub const LONGEST_PATH: usize = 1_024;

  /// Maximum level or preset name length in characters.
  pub const LONGEST_NAME: usize = 128;

  /// Maximum settings per start.
  pub const MOST_SETS: usize = 64;

  /// Maximum length of one setting in characters.
  pub const LONGEST_SET: usize = 512;

  /// Maximum seed: the largest integer JSON clients write exactly, so the game plays the seed the agent passed.
  pub const MOST_SEED: u64 = (1 << 53) - 1;

  /// Creates a start of `level` on the tree at `root` with default options.
  pub fn new(root: impl Into<String>, level: impl Into<String>) -> Self {
    Self {
      root: root.into(),
      level: Some(level.into()),
      ..Self::default()
    }
  }

  /// Parses `game_start` `arguments` without checking them.
  ///
  /// # Errors
  ///
  /// Returns an error for a mistyped field, an invalid option value, an unknown field, or a missing root.
  pub fn of(arguments: &Value) -> Result<Self, String> {
    serde_json::from_value(arguments.clone()).map_err(|error| format!("game_start's arguments do not read: {error}"))
  }

  /// Returns why the game cannot start with these options, if so: an empty or oversized value, a missing level, a level
  /// beside a replay with mode or seed, a replay that also records, or a setting not in `path=value` form.
  pub fn check(&self) -> Option<String> {
    Self::check_text("root", &self.root, Self::LONGEST_PATH)
      .or_else(|| self.check_replay())
      .or_else(|| {
        [
          ("level", self.level.as_deref(), Self::LONGEST_NAME),
          ("replay", self.replay.as_deref(), Self::LONGEST_PATH),
          ("record", self.record.as_deref(), Self::LONGEST_PATH),
          ("preset", self.preset.as_deref(), Self::LONGEST_NAME),
        ]
        .into_iter()
        .find_map(|(name, value, longest)| value.and_then(|value| Self::check_text(name, value, longest)))
      })
      .or_else(|| {
        self
          .seed
          .filter(|seed| *seed > Self::MOST_SEED)
          .map(|seed| format!("'seed' {seed} is past {}, the largest seed taken", Self::MOST_SEED))
      })
      .or_else(|| self.check_sets())
  }

  /// Returns the command line, one word per option (`--name=value`, so dash-leading values stay values) in documented
  /// order; the bridge adds `--mcp`.
  pub fn create_command_line(&self) -> Vec<String> {
    let mut line: Vec<String> = vec![format!("--root={}", self.root)];

    line.extend(self.level.iter().map(|level| format!("--level={level}")));
    line.extend(self.mode.map(|mode| format!("--mode={}", mode.get_name())));
    line.extend(self.seed.map(|seed| format!("--seed={seed}")));
    line.extend(self.preset.iter().map(|preset| format!("--preset={preset}")));
    line.extend(self.sets.iter().map(|set| format!("--set={set}")));
    line.extend(self.record.iter().map(|file| format!("--record={file}")));
    line.extend(self.replay.iter().map(|file| format!("--replay={file}")));
    line.extend(self.is_paused.then(|| String::from("--paused")));
    line.extend(
      self
        .window_input
        .map(|window_input| format!("--window-input={}", window_input.get_name())),
    );

    line
  }

  /// Returns why the replay setup is invalid, if so: a replay that records or names a level, mode or seed, or a
  /// non-replay without a level.
  fn check_replay(&self) -> Option<String> {
    if self.replay.is_none() {
      return self
        .level
        .is_none()
        .then(|| String::from("name the 'level' to play, or a recording to 'replay'"));
    }

    if self.record.is_some() {
      return Some(String::from(
        "'replay' and 'record' cannot go together: a replay steps a recording again; record in a start of its own",
      ));
    }

    [
      ("level", self.level.is_some()),
      ("mode", self.mode.is_some()),
      ("seed", self.seed.is_some()),
    ]
    .into_iter()
    .find(|(_, is_named)| *is_named)
    .map(|(name, _)| {
      format!("'{name}' cannot go with 'replay': a replay takes its level, seed and mode from its recording")
    })
  }

  /// Returns why the run settings are invalid, if so: too many, too long, or not `path=value` with a path, as the game
  /// reads `--set`.
  fn check_sets(&self) -> Option<String> {
    if self.sets.len() > Self::MOST_SETS {
      return Some(format!(
        "'set' holds {} settings, past the {} one start may set",
        self.sets.len(),
        Self::MOST_SETS
      ));
    }

    self.sets.iter().find_map(|set| {
      let length: usize = set.chars().count();

      if length > Self::LONGEST_SET {
        return Some(format!(
          "a 'set' entry is {length} characters long, past the {}",
          Self::LONGEST_SET
        ));
      }

      let is_named: bool = set.split_once('=').is_some_and(|(path, _)| !path.trim().is_empty());

      (!is_named).then(|| format!("'set' entry '{set}' is not path=value, as view.shadows.resolution=2048"))
    })
  }

  /// Returns why field `name`'s `value` is invalid, if so: empty or longer than `longest` characters.
  fn check_text(name: &str, value: &str, longest: usize) -> Option<String> {
    let length: usize = value.chars().count();

    if value.trim().is_empty() {
      return Some(format!("'{name}' is empty"));
    }

    (length > longest).then(|| format!("'{name}' is {length} characters long, past the {longest}"))
  }
}
