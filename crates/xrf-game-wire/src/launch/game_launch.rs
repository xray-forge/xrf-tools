use serde::Deserialize;
use serde_json::Value;

use crate::launch::game_launch_mode::GameLaunchMode;
use crate::launch::game_launch_window_input::GameLaunchWindowInput;

/// Game start options, one field per game command-line option the bridge may pass: tree `root`, the `spawn` started at
/// once or the save file opened at once (`load`), movement mode, seed, difficulty, replay or record file, start paused,
/// a replay fast-forwarded, ending the game or saved and loaded back every so many ticks, no caches, a verified replay,
/// preset, run settings, window input, a hidden window drawn or no window at all, and the run's level. Unset fields
/// keep the game's defaults: no game started, walking, a clock seed, the game's difficulty, running, a replay at the
/// game's rate played on past its end, a window, the settings file, window input on and the build's level; but a
/// windowed game's hidden window is drawn unless `draw_hidden` is false, as an agent captures the game wherever its
/// window is. No development option (`mode`, `paused`) is written unless set, so a release run refuses only what was
/// asked of it. Values are bounded before any process starts (`check`); which options go together, which a run's level
/// takes and which names a difficulty takes are the game's to judge, a refused start exiting with
/// [`Self::USAGE_EXIT_CODE`] and its reason on standard error. The game starts with an argument list, never a shell
/// (`create_command_line`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameLaunch {
  /// Game tree root directory.
  pub root: String,
  /// Spawn a new game starts from at once (`all`), passed to `start`; `None` starts no game,
  /// or the replay's or save's.
  pub spawn: Option<String>,
  /// Save file a game opens from at once, its spawn and seed its own, passed to `load`.
  pub load: Option<String>,
  /// Movement mode; walking when unset.
  pub mode: Option<GameLaunchMode>,
  /// Seed of the game `spawn` starts; from the clock when unset.
  pub seed: Option<u64>,
  /// Difficulty the game `spawn` starts is played at, by a name the game's description lists for `start`; the game's
  /// own default when unset. The game judges the name.
  pub difficulty: Option<String>,
  /// Recording to replay, supplying spawn, seed and mode, passed to `replay`, or to `verify` in a headless run.
  pub replay: Option<String>,
  /// File to record the game `spawn` or `load` starts to, overwritten; beside `replay`, the replay recorded again to
  /// its end with this build's state digests.
  pub record: Option<String>,
  /// Whether the game `spawn`, `load` or `replay` starts is held at its first tick.
  #[serde(default, rename = "paused")]
  pub is_paused: bool,
  /// Whether the replay's ticks step back to back rather than at the game's rate, until its end.
  #[serde(default, rename = "fast_forward")]
  pub is_fast_forward: bool,
  /// Whether the game exits at the replay's end, its exit code the verdict (`--exit-at-end`).
  #[serde(default, rename = "exit_at_end")]
  pub is_exit_at_end: bool,
  /// Whether every load derives its data from the tree again, reading and keeping nothing in the game's caches
  /// (`--no-cache`), as a test reading only the tree wants; the game's caches are used unless given.
  #[serde(default, rename = "no_cache")]
  pub is_uncached: bool,
  /// Ticks between two saves of the replay's state loaded back in memory (`--save-every`), checking that a loaded game
  /// steps on as the saved one; none unless given.
  pub save_every: Option<u64>,
  /// Whether the game verifies the replay to its end with no window, settings or endpoint (`verify`), as a bridge
  /// checks a recording; set by the bridge alone, never read from a tool's arguments, so no start of a driven game can
  /// ask for it.
  #[serde(skip)]
  pub is_headless: bool,
  /// Game preset replacing the settings file's.
  pub preset: Option<String>,
  /// Run settings as `path=value`, applied in order over the settings file.
  #[serde(default, rename = "set")]
  pub sets: Vec<String>,
  /// Whether window input plays; on when unset.
  pub window_input: Option<GameLaunchWindowInput>,
  /// Whether the window's frames are drawn while it is hidden, covered or minimised on macOS, so loads settle and
  /// captures answer wherever it is (`--draw-hidden`); on in a windowed game unless false, a player's own run drawing
  /// nothing hidden, and off in a headless one unless true.
  pub draw_hidden: Option<bool>,
  /// Whether the game opens no window and is drawn offscreen, seen in captures alone (`--offscreen`), on a machine
  /// with a desktop or without one; a window unless asked.
  #[serde(default, rename = "offscreen")]
  pub is_offscreen: bool,
  /// Whether a windowed game runs as a development one, running the development commands and options
  /// (`--development`), or as a release one refusing them (`--no-development`); the build's own level when unset, a
  /// development one in a build with debug assertions.
  pub development: Option<bool>,
}

impl GameLaunch {
  /// Log target of a bridge's whole session: the endpoint's requests, answers, attaches and leaves, and the game's
  /// window input switched, so one filter (`log level xrf_game::control debug`) shows it.
  pub const LOG_TARGET: &'static str = "xrf_game::control";

  /// The verb starting a new game from `spawn`, whose arguments a game's description lists, a difficulty's names
  /// among them.
  pub const START_VERB: &'static str = "start";

  /// Maximum path length in characters for root, load, replay and record.
  pub const LONGEST_PATH: usize = 1_024;

  /// Maximum spawn, difficulty or preset name length in characters.
  pub const LONGEST_NAME: usize = 128;

  /// Maximum settings per start.
  pub const MOST_SETS: usize = 64;

  /// Maximum length of one setting in characters.
  pub const LONGEST_SET: usize = 512;

  /// Maximum ticks between two saves loaded back while replaying: about three hours of play.
  pub const MOST_SAVE_EVERY: u64 = 1_000_000;

  /// Maximum seed: the largest integer JSON clients write exactly, so the game plays the seed the agent passed.
  pub const MOST_SEED: u64 = (1 << 53) - 1;

  /// Exit code of a game that ended at its replay's end (`exit_at_end`) having parted from the recording, unless it
  /// recorded the replay again; 0 when it passed, 1 when the run failed.
  pub const PARTED_EXIT_CODE: u8 = 2;

  /// Exit code of a game that refused its command line before anything of a run started: an option it does not take,
  /// a value it does not read, or options that cannot go together, its reason on standard error. BSD's `EX_USAGE`, so
  /// no exit code of a run means it.
  pub const USAGE_EXIT_CODE: u8 = 64;

  /// Creates a start of a new game from `spawn` on the tree at `root` with default options.
  pub fn new(root: impl Into<String>, spawn: impl Into<String>) -> Self {
    Self {
      root: root.into(),
      spawn: Some(spawn.into()),
      ..Self::default()
    }
  }

  /// Parses start `arguments` without checking them.
  ///
  /// # Errors
  ///
  /// Returns an error for a mistyped field, an invalid option value, an unknown field, or a missing root.
  pub fn of(arguments: &Value) -> Result<Self, String> {
    Self::deserialize(arguments).map_err(|error| format!("the arguments do not read: {error}"))
  }

  /// Returns why the game cannot start with these values, if so: an empty or oversized value, or a setting not in
  /// `path=value` form. Whether the options go together is the game's to judge.
  pub fn check(&self) -> Option<String> {
    Self::check_text("root", &self.root, Self::LONGEST_PATH)
      .or_else(|| {
        [
          ("spawn", self.spawn.as_deref(), Self::LONGEST_NAME),
          ("difficulty", self.difficulty.as_deref(), Self::LONGEST_NAME),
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
      .or_else(|| self.check_sets())
  }

  /// Returns the command line: the verb the start names, `verify` for a headless run, else `replay`, `load` or `start`
  /// for the first of `replay`, `load` and `spawn` given, none for the menu; then one word per option (`--name=value`)
  /// in documented order, the run's level where set and `--mcp` on a windowed game's, which serves the bridge over its
  /// standard streams; and after `--` the verb's own values, so a value starting with a dash stays a value: `start`'s
  /// spawn, seed and difficulty in the console's order, a difficulty without a seed passed over it as the console
  /// passes it. A field the verb takes no value for is written as the option of its own name (`--seed=7` beside
  /// `load`), for the game to refuse.
  pub fn create_command_line(&self) -> Vec<String> {
    let verb: GameLaunchVerb = GameLaunchVerb::of(self);
    let mut line: Vec<String> = verb.get_name().map(String::from).into_iter().collect();

    line.push(format!("--root={}", self.root));
    line.extend(
      self
        .spawn
        .iter()
        .filter(|_| verb != GameLaunchVerb::Start)
        .map(|spawn| format!("--spawn={spawn}")),
    );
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
        .difficulty
        .iter()
        .filter(|_| verb != GameLaunchVerb::Start)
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
      GameLaunchVerb::Start => self
        .spawn
        .iter()
        .cloned()
        .chain(self.seed.map(|seed| seed.to_string()))
        .chain(self.difficulty.iter().cloned())
        .collect(),
      GameLaunchVerb::Load => self.load.iter().cloned().collect(),
      GameLaunchVerb::Replay | GameLaunchVerb::Verify => self.replay.iter().cloned().collect(),
    };

    if !values.is_empty() {
      line.push(String::from("--"));
      line.extend(values);
    }

    line
  }

  /// Returns whether the game is told to draw its window while hidden: as `draw_hidden` says, else unless headless or
  /// offscreen, since such a game opens no window to hide.
  pub fn is_drawn_hidden(&self) -> bool {
    self.draw_hidden.unwrap_or(!self.is_headless && !self.is_offscreen)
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

/// The verb a start's command line names, chosen by its fields alone; the game judges what goes with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GameLaunchVerb {
  /// No verb: the window opens on the menu.
  Menu,
  /// `start <spawn> [seed] [difficulty]`.
  Start,
  /// `load <file>`.
  Load,
  /// `replay <file>`, windowed.
  Replay,
  /// `verify <file>`, headless.
  Verify,
}

impl GameLaunchVerb {
  /// Returns the verb `launch` names: `verify` when headless, else that of the first of its replay, save and spawn.
  fn of(launch: &GameLaunch) -> Self {
    if launch.is_headless {
      Self::Verify
    } else if launch.replay.is_some() {
      Self::Replay
    } else if launch.load.is_some() {
      Self::Load
    } else if launch.spawn.is_some() {
      Self::Start
    } else {
      Self::Menu
    }
  }

  /// Returns the verb's word; `None` for the menu, which is the bare command line.
  fn get_name(self) -> Option<&'static str> {
    match self {
      Self::Menu => None,
      Self::Start => Some(GameLaunch::START_VERB),
      Self::Load => Some("load"),
      Self::Replay => Some("replay"),
      Self::Verify => Some("verify"),
    }
  }

  /// Returns whether the verb replays the recording `replay` names.
  fn is_replay(self) -> bool {
    matches!(self, Self::Replay | Self::Verify)
  }
}
