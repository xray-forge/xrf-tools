use serde::Deserialize;
use serde_json::Value;

use crate::bridge::game_launch_mode::GameLaunchMode;
use crate::bridge::game_launch_window_input::GameLaunchWindowInput;

/// What `game_start` starts the game with, a field for each option of the game's command line the bridge may pass, so
/// there is one way to say each: the tree's `root`, the `level`, how the player moves, the new game's seed, a recording
/// to replay or one to write, whether it starts paused, a preset, settings for the run, and whether the window's own
/// input plays. Unset, each is the game's own default: flying, a seed made from the clock, running, the settings
/// file's preset and values, and the window's input playing.
///
/// Every value is bounded and every contradiction the game would refuse is refused before a process starts
/// (`check`); the game is then started with an argument list, never through a shell (`create_command_line`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameLaunch {
  /// The game tree's root folder.
  pub root: String,
  /// The level's name; none only for a replay, which opens its recording's.
  pub level: Option<String>,
  /// How the player moves, flying unless given.
  pub mode: Option<GameLaunchMode>,
  /// The new game's seed, made from the clock unless given.
  pub seed: Option<u64>,
  /// A recording to step again, its level, seed and mode taken from it.
  pub replay: Option<String>,
  /// A file to record the session to, made anew.
  pub record: Option<String>,
  /// Whether the game starts held at its first tick.
  #[serde(default, rename = "paused")]
  pub is_paused: bool,
  /// A preset of the game's own in place of the settings file's.
  pub preset: Option<String>,
  /// Settings for this run, each `path=value`, applied over the settings file in order.
  #[serde(default, rename = "set")]
  pub sets: Vec<String>,
  /// Whether the window's own input plays, on unless given.
  pub window_input: Option<GameLaunchWindowInput>,
}

impl GameLaunch {
  /// The longest a path may be, in characters: the root, a recording to replay or to write.
  pub const LONGEST_PATH: usize = 1_024;

  /// The longest a level's or a preset's name may be, in characters.
  pub const LONGEST_NAME: usize = 128;

  /// The most settings one start may set.
  pub const MOST_SETS: usize = 64;

  /// The longest one setting may be, in characters.
  pub const LONGEST_SET: usize = 512;

  /// The largest seed taken: the largest whole number a JSON client writes exactly, so the seed an agent passes is the
  /// seed the game plays.
  pub const MOST_SEED: u64 = (1 << 53) - 1;

  /// A start of `level` on the tree at `root`, every other option the game's default.
  pub fn new(root: impl Into<String>, level: impl Into<String>) -> Self {
    Self {
      root: root.into(),
      level: Some(level.into()),
      ..Self::default()
    }
  }

  /// What `game_start`'s `arguments` ask, read as given and not yet checked.
  ///
  /// # Errors
  ///
  /// Returns why they do not read as a start: a field of the wrong kind, a value no option takes, a field the tool
  /// has not, or no root.
  pub fn of(arguments: &Value) -> Result<Self, String> {
    serde_json::from_value(arguments.clone()).map_err(|error| format!("game_start's arguments do not read: {error}"))
  }

  /// Why the game cannot be started so, none where it can: a value empty or past its bound, a level missing where one
  /// is needed or named beside a replay with a mode or a seed, a replay asked to record too, or a setting that is not
  /// `path=value`.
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

  /// The game's command line for this start, each option a word of its own (`--name=value`, so a value starting with
  /// a dash is still the option's), in the order the game documents them; the bridge adds `--mcp`.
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

  /// Why a replay cannot be started so, or a start that is none: a replay with a recording to write, or naming a
  /// level, mode or seed, which it takes from its recording; any other start without a level.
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

  /// Why the settings for this run cannot be taken, none where they can: too many, one too long, or one that is not
  /// `path=value` with a path, as the game reads `--set`.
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

  /// Why `value`, the field `name`, cannot be taken, none where it can: empty, or longer than `longest` characters.
  fn check_text(name: &str, value: &str, longest: usize) -> Option<String> {
    let length: usize = value.chars().count();

    if value.trim().is_empty() {
      return Some(format!("'{name}' is empty"));
    }

    (length > longest).then(|| format!("'{name}' is {length} characters long, past the {longest}"))
  }
}
