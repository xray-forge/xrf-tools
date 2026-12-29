use std::time::Duration;

use serde::Deserialize;
use serde_json::Value;

use crate::launch::game_launch_mode::GameLaunchMode;
use crate::launch::game_launch_window_input::GameLaunchWindowInput;

/// Start options of a game, one field for each command-line option a bridge may pass.
///
/// An unset field keeps the game's default. The one exception is `draw_hidden`: a windowed game draws its hidden window
/// unless the field is false, so an agent can capture it wherever the window is. Development options (`mode`, `paused`)
/// are written only when set, so a release run refuses only what was asked for.
///
/// [`Self::check`] bounds the values before a process starts. The game alone decides which options go together, which
/// ones a run's level takes and which difficulties and presets exist; it refuses a start by exiting with
/// [`Self::USAGE_EXIT_CODE`] and the reason on standard error. The game starts from an argument list, never through a
/// shell ([`Self::create_command_line`]).
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameLaunch {
  /// Root directory of the game tree.
  pub root: String,
  /// New game to start at once, by the name of its definition (`default`), passed to `start`; `None` starts the
  /// replay's or save's game, or none.
  pub game: Option<String>,
  /// Save file that a game opens from at once, with the save's seed, passed to `load`.
  pub load: Option<String>,
  /// Movement mode; walking when unset.
  pub mode: Option<GameLaunchMode>,
  /// Seed of the new game; taken from the clock when unset.
  pub seed: Option<u64>,
  /// Presets of the new game's difficulties, each as `difficulty:preset` (`--difficulty`). One not named is at the
  /// new game's own preset. The game checks the names.
  #[serde(default)]
  pub difficulties: Vec<String>,
  /// Recording to replay, which gives the new game, seed and mode. It is passed to `replay`, or to `verify` in a
  /// headless run.
  pub replay: Option<String>,
  /// File that the game started by `game` or `load` is recorded to, overwritten. With `replay`, the replay is
  /// recorded again to its end with this build's state digests.
  pub record: Option<String>,
  /// Whether the game started by `game`, `load` or `replay` is held at its first tick.
  #[serde(default, rename = "paused")]
  pub is_paused: bool,
  /// Whether the replay's ticks run back to back until its end, instead of at the game's rate.
  #[serde(default, rename = "fast_forward")]
  pub is_fast_forward: bool,
  /// Whether the game exits at the replay's end with the verdict as its exit code (`--exit-at-end`).
  #[serde(default, rename = "exit_at_end")]
  pub is_exit_at_end: bool,
  /// Whether every load derives its data from the tree again, without reading or writing the game's caches
  /// (`--no-cache`).
  #[serde(default, rename = "no_cache")]
  pub is_uncached: bool,
  /// Ticks between two saves of the replay's state that are loaded back in memory (`--save-every`), to check that a
  /// loaded game continues as the saved one; none when unset.
  pub save_every: Option<u64>,
  /// Whether the game verifies the replay to its end with no window, settings or endpoint (`verify`). Only the bridge
  /// sets it; it is never read from a tool's arguments, so no `game_start` can request it.
  #[serde(skip)]
  pub is_headless: bool,
  /// Game preset that replaces the one in the settings file.
  pub preset: Option<String>,
  /// Run settings as `path=value`, applied in order over the settings file.
  #[serde(default, rename = "set")]
  pub sets: Vec<String>,
  /// Whether window input reaches the game; on when unset.
  pub window_input: Option<GameLaunchWindowInput>,
  /// Whether frames are drawn while the window is covered, or minimised on macOS, so loads settle and captures work
  /// wherever it is (`--draw-hidden`). Unset, it is on for a windowed game and off for a headless or offscreen one.
  pub draw_hidden: Option<bool>,
  /// Whether the game opens no window and is drawn offscreen, visible only in captures (`--offscreen`). It works with
  /// or without a desktop.
  #[serde(default, rename = "offscreen")]
  pub is_offscreen: bool,
  /// Whether a windowed game is a development run, which takes the development commands and options (`--development`),
  /// or a release run, which refuses them (`--no-development`). Unset, the build decides: a development run with debug
  /// assertions.
  pub development: Option<bool>,
}

impl GameLaunch {
  /// Log target of a bridge's whole session: the endpoint's requests, answers, attaches and detaches, and the switches
  /// of the game's window input. The console line `log level xrf_game::control debug` shows it.
  pub const LOG_TARGET: &'static str = "xrf_game::control";

  /// Verb that starts a new `game`. The game's description lists its arguments.
  pub const START_VERB: &'static str = "start";

  /// Maximum path length in characters, for root, load, replay and record.
  pub const LONGEST_PATH: usize = 1_024;

  /// Maximum length in characters of a new game's or a game preset's name.
  pub const LONGEST_NAME: usize = 128;

  /// Maximum number of difficulties that one start names a preset of.
  pub const MOST_DIFFICULTIES: usize = 64;

  /// Maximum length of one difficulty with its preset in characters, that of a word of the console's `start`.
  pub const LONGEST_DIFFICULTY: usize = 128;

  /// Maximum number of settings in one start.
  pub const MOST_SETS: usize = 64;

  /// Maximum length of one setting in characters.
  pub const LONGEST_SET: usize = 512;

  /// Maximum ticks between two saves loaded back during a replay, about three hours of play.
  pub const MOST_SAVE_EVERY: u64 = 1_000_000;

  /// Maximum seed, the largest integer every JSON client writes exactly.
  pub const MOST_SEED: u64 = (1 << 53) - 1;

  /// Exit code of a game that ended with its replay (`exit_at_end`) after diverging from the recording, unless it
  /// recorded the replay again. The code is 0 when the replay passed and 1 when the run failed.
  pub const PARTED_EXIT_CODE: u8 = 2;

  /// Exit code of a game that refused its command line before the run started: an option it does not take, a value it
  /// cannot read, or options that contradict each other. The reason is on standard error. The value is BSD's
  /// `EX_USAGE`, which no exit of a run uses.
  pub const USAGE_EXIT_CODE: u8 = 64;

  /// Longest shutdown of a windowed game from its quit, after which it logs the step it is stuck at and exits with
  /// code 1. Wait longer than this before killing one, so its log names the step.
  pub const SHUTDOWN_LIMIT: Duration = Duration::from_secs(10);

  /// Creates the start of the new game `game` on the tree at `root`, with default options.
  pub fn new(root: impl Into<String>, game: impl Into<String>) -> Self {
    Self {
      root: root.into(),
      game: Some(game.into()),
      ..Self::default()
    }
  }

  /// Parses the start `arguments` without checking their bounds.
  ///
  /// # Errors
  ///
  /// Returns an error for a mistyped field, an invalid option value, an unknown field, or a missing root.
  pub fn of(arguments: &Value) -> Result<Self, String> {
    Self::deserialize(arguments).map_err(|error| format!("the arguments do not read: {error}"))
  }

  /// Returns the reason the values are out of bounds: an empty or overlong text, a seed above [`Self::MOST_SEED`],
  /// `save_every` above [`Self::MOST_SAVE_EVERY`], too many difficulties or settings, or one not in its form. `None`
  /// when valid. The game checks whether the options go together.
  pub fn check(&self) -> Option<String> {
    Self::check_text("root", &self.root, Self::LONGEST_PATH)
      .or_else(|| {
        [
          ("game", self.game.as_deref(), Self::LONGEST_NAME),
          ("load", self.load.as_deref(), Self::LONGEST_PATH),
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
      .or_else(|| {
        self
          .save_every
          .filter(|every| *every > Self::MOST_SAVE_EVERY)
          .map(|every| {
            format!(
              "'save_every' {every} is past {}, the most ticks taken",
              Self::MOST_SAVE_EVERY
            )
          })
      })
      .or_else(|| self.check_difficulties())
      .or_else(|| self.check_sets())
  }

  /// Creates the command line of the start.
  ///
  /// The verb comes first: `verify` for a headless run, otherwise `replay`, `load` or `start` for the first set of
  /// `replay`, `load` and `game`, and none for the menu. Then each option is one word (`--name=value`), in a fixed
  /// order that ends with the run's level and, for a windowed game, `--mcp`, which serves the bridge over the standard
  /// streams.
  ///
  /// The verb's own values follow `--`, so a value starting with a dash stays a value. For `start` it is the
  /// seed, if set. A field the verb takes no value for is written as the option of its name (`--seed=7` with `load`),
  /// which the game refuses.
  pub fn create_command_line(&self) -> Vec<String> {
    let verb: GameLaunchVerb = GameLaunchVerb::of(self);
    let mut line: Vec<String> = verb.get_name().map(String::from).into_iter().collect();

    line.push(format!("--root={}", self.root));
    line.extend(self.game.iter().map(|game| format!("--game={game}")));
    line.extend(
      self
        .load
        .iter()
        .filter(|_| verb != GameLaunchVerb::Load)
        .map(|file| format!("--load={file}")),
    );
    line.extend(
      self
        .replay
        .iter()
        .filter(|_| !verb.is_replay())
        .map(|file| format!("--replay={file}")),
    );
    line.extend(self.mode.map(|mode| format!("--mode={}", mode.get_name())));
    line.extend(
      self
        .seed
        .filter(|_| verb != GameLaunchVerb::Start)
        .map(|seed| format!("--seed={seed}")),
    );
    line.extend(
      self
        .difficulties
        .iter()
        .map(|difficulty| format!("--difficulty={difficulty}")),
    );
    line.extend(self.preset.iter().map(|preset| format!("--preset={preset}")));
    line.extend(self.sets.iter().map(|set| format!("--set={set}")));
    line.extend(self.record.iter().map(|file| format!("--record={file}")));
    line.extend(self.is_paused.then(|| String::from("--paused")));
    line.extend(self.is_fast_forward.then(|| String::from("--fast-forward")));
    line.extend(self.is_exit_at_end.then(|| String::from("--exit-at-end")));
    line.extend(self.save_every.map(|every| format!("--save-every={every}")));
    line.extend(self.is_uncached.then(|| String::from("--no-cache")));
    line.extend(
      self
        .window_input
        .map(|window_input| format!("--window-input={}", window_input.get_name())),
    );
    line.extend(self.is_drawn_hidden().then(|| String::from("--draw-hidden")));
    line.extend(self.is_offscreen.then(|| String::from("--offscreen")));
    line.extend(
      self
        .development
        .filter(|_| !self.is_headless)
        .map(|is_development| match is_development {
          true => String::from("--development"),
          false => String::from("--no-development"),
        }),
    );
    line.extend((!self.is_headless).then(|| String::from("--mcp")));

    let values: Vec<String> = match verb {
      GameLaunchVerb::Menu => Vec::new(),
      GameLaunchVerb::Start => self.seed.iter().map(u64::to_string).collect(),
      GameLaunchVerb::Load => self.load.iter().cloned().collect(),
      GameLaunchVerb::Replay | GameLaunchVerb::Verify => self.replay.iter().cloned().collect(),
    };

    if !values.is_empty() {
      line.push(String::from("--"));
      line.extend(values);
    }

    line
  }

  /// Returns whether the game draws its window while hidden: the value of `draw_hidden`, otherwise true for a game that
  /// opens a window.
  pub fn is_drawn_hidden(&self) -> bool {
    self.draw_hidden.unwrap_or(!self.is_headless && !self.is_offscreen)
  }

  /// Returns the reason the difficulties are invalid: too many, one too long, or one that is not `difficulty:preset`.
  /// `None` when valid.
  fn check_difficulties(&self) -> Option<String> {
    Self::check_entries(
      "difficulties",
      &self.difficulties,
      Self::MOST_DIFFICULTIES,
      Self::LONGEST_DIFFICULTY,
    )
    .or_else(|| {
      self
        .difficulties
        .iter()
        .find(|entry| {
          !entry
            .split_once(':')
            .is_some_and(|(difficulty, preset)| !difficulty.trim().is_empty() && !preset.trim().is_empty())
        })
        .map(|entry| format!("'difficulties' entry '{entry}' is not difficulty:preset, as gameplay:veteran"))
    })
  }

  /// Returns the reason the run settings are invalid: too many, one too long, or one that is not `path=value` with a
  /// path, the form of `--set`. `None` when valid.
  fn check_sets(&self) -> Option<String> {
    Self::check_entries("set", &self.sets, Self::MOST_SETS, Self::LONGEST_SET).or_else(|| {
      self
        .sets
        .iter()
        .find(|entry| !entry.split_once('=').is_some_and(|(path, _)| !path.trim().is_empty()))
        .map(|entry| format!("'set' entry '{entry}' is not path=value, as view.shadows.resolution=2048"))
    })
  }

  /// Returns the reason the `entries` of the field `name` are too many, or one is too long. `None` when valid.
  fn check_entries(name: &str, entries: &[String], most: usize, longest: usize) -> Option<String> {
    if entries.len() > most {
      return Some(format!(
        "'{name}' holds {} entries, past the {most} one start may name",
        entries.len()
      ));
    }

    entries
      .iter()
      .map(|entry| entry.chars().count())
      .find(|length| *length > longest)
      .map(|length| format!("a '{name}' entry is {length} characters long, past the {longest}"))
  }

  /// Returns the reason `value` of the field `name` is invalid: blank or longer than `longest` characters. `None` when
  /// valid.
  fn check_text(name: &str, value: &str, longest: usize) -> Option<String> {
    let length: usize = value.chars().count();

    if value.trim().is_empty() {
      return Some(format!("'{name}' is empty"));
    }

    (length > longest).then(|| format!("'{name}' is {length} characters long, past the {longest}"))
  }
}

/// Verb of a start's command line, chosen by the fields alone; the game checks what goes with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GameLaunchVerb {
  /// No verb, which opens the window on the menu.
  Menu,
  /// `start [seed]`.
  Start,
  /// `load <file>`.
  Load,
  /// `replay <file>`, windowed.
  Replay,
  /// `verify <file>`, headless.
  Verify,
}

impl GameLaunchVerb {
  /// Returns the verb of `launch`: `verify` when headless, otherwise that of the first set of its replay, save and
  /// new game.
  fn of(launch: &GameLaunch) -> Self {
    if launch.is_headless {
      Self::Verify
    } else if launch.replay.is_some() {
      Self::Replay
    } else if launch.load.is_some() {
      Self::Load
    } else if launch.game.is_some() {
      Self::Start
    } else {
      Self::Menu
    }
  }

  /// Returns the word of the verb; `None` for the menu, which is the bare command line.
  fn get_name(self) -> Option<&'static str> {
    match self {
      Self::Menu => None,
      Self::Start => Some(GameLaunch::START_VERB),
      Self::Load => Some("load"),
      Self::Replay => Some("replay"),
      Self::Verify => Some("verify"),
    }
  }

  /// Returns whether the verb replays the recording in `replay`.
  fn is_replay(self) -> bool {
    matches!(self, Self::Replay | Self::Verify)
  }
}
