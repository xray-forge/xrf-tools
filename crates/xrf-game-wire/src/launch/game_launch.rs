use serde::Deserialize;
use serde_json::Value;

use crate::launch::game_launch_mode::GameLaunchMode;
use crate::launch::game_launch_options::GameLaunchOptions;
use crate::launch::game_launch_window_input::GameLaunchWindowInput;

/// Game start options, one field per game command-line option the bridge may pass: tree `root`, the `spawn` started at
/// once or the save file opened at once (`load`), movement mode, seed, replay or record file, start paused, a replay
/// fast-forwarded, ending the game or saved and loaded back every so many ticks, a headless run, preset, run settings,
/// window input and a hidden window drawn. Unset fields keep the game's defaults: no game started, flying, a clock
/// seed, running, a replay at the game's rate played on past its end, a window, the settings file, and window input
/// on; but a windowed game's hidden window is drawn unless `draw_hidden` is false, as an agent captures the game
/// wherever its window is. Values are bounded and contradictions refused before any process starts (`check`, the
/// game's own rules in [`GameLaunchOptions`]); the game starts with an argument list, never a shell
/// (`create_command_line`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameLaunch {
  /// Game tree root directory.
  pub root: String,
  /// Spawn a new game starts from at once (`all`), passed as `--start`; `None` starts no game, or the replay's or
  /// save's.
  pub spawn: Option<String>,
  /// Save file a game opens from at once, its spawn and seed its own, passed as `--load`.
  pub load: Option<String>,
  /// Movement mode; flying when unset.
  pub mode: Option<GameLaunchMode>,
  /// Seed of the game `spawn` starts; from the clock when unset.
  pub seed: Option<u64>,
  /// Recording to replay, supplying spawn, seed and mode.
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
  /// Ticks between two saves of the replay's state loaded back in memory (`--save-every`), checking that a loaded game
  /// steps on as the saved one; none unless given.
  pub save_every: Option<u64>,
  /// Whether the game replays with no window, settings or endpoint (`--headless`), as a bridge verifies a recording;
  /// set by the bridge alone, never read from a tool's arguments, so no start of a driven game can ask for it.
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
}

impl GameLaunch {
  /// Log target of a bridge's whole session: the endpoint's requests, answers, attaches and leaves, and the game's
  /// window input switched, so one filter (`log_level xrf_game::control debug`) shows it.
  pub const LOG_TARGET: &'static str = "xrf_game::control";

  /// Maximum path length in characters for root, load, replay and record.
  pub const LONGEST_PATH: usize = 1_024;

  /// Maximum spawn or preset name length in characters.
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

  /// Returns why the game cannot start with these options, if so: an empty or oversized value, options that cannot go
  /// together ([`GameLaunchOptions::check`]), or a setting not in `path=value` form.
  pub fn check(&self) -> Option<String> {
    Self::check_text("root", &self.root, Self::LONGEST_PATH)
      .or_else(|| self.get_options().check())
      .or_else(|| {
        [
          ("spawn", self.spawn.as_deref(), Self::LONGEST_NAME),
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

  /// Returns the command line, one word per option (`--name=value`, so dash-leading values stay values) in documented
  /// order; the bridge adds `--mcp` to a windowed game's.
  pub fn create_command_line(&self) -> Vec<String> {
    let mut line: Vec<String> = vec![format!("--root={}", self.root)];

    line.extend(self.spawn.iter().map(|spawn| format!("--start={spawn}")));
    line.extend(self.load.iter().map(|file| format!("--load={file}")));
    line.extend(self.mode.map(|mode| format!("--mode={}", mode.get_name())));
    line.extend(self.seed.map(|seed| format!("--seed={seed}")));
    line.extend(self.preset.iter().map(|preset| format!("--preset={preset}")));
    line.extend(self.sets.iter().map(|set| format!("--set={set}")));
    line.extend(self.record.iter().map(|file| format!("--record={file}")));
    line.extend(self.replay.iter().map(|file| format!("--replay={file}")));
    line.extend(self.is_paused.then(|| String::from("--paused")));
    line.extend(self.is_fast_forward.then(|| String::from("--fast-forward")));
    line.extend(self.is_exit_at_end.then(|| String::from("--exit-at-end")));
    line.extend(self.save_every.map(|every| format!("--save-every={every}")));
    line.extend(self.is_headless.then(|| String::from("--headless")));
    line.extend(
      self
        .window_input
        .map(|window_input| format!("--window-input={}", window_input.get_name())),
    );
    line.extend(self.is_drawn_hidden().then(|| String::from("--draw-hidden")));

    line
  }

  /// Returns whether the game is told to draw its window while hidden: as `draw_hidden` says, else unless headless,
  /// since a headless game opens no window.
  pub fn is_drawn_hidden(&self) -> bool {
    self.draw_hidden.unwrap_or(!self.is_headless)
  }

  /// Returns which start options these name, for the rules the game applies to its own command line too: those of the
  /// line the bridge starts the game with, its command line (`create_command_line`) and the `--mcp` it adds to a
  /// windowed game's.
  pub fn get_options(&self) -> GameLaunchOptions<'_> {
    GameLaunchOptions {
      is_spawn_named: self.spawn.is_some(),
      is_load_named: self.load.is_some(),
      is_mode_named: self.mode.is_some(),
      is_seed_named: self.seed.is_some(),
      replay: self.replay.as_deref(),
      record: self.record.as_deref(),
      is_paused: self.is_paused,
      is_fast_forward: self.is_fast_forward,
      is_exit_at_end: self.is_exit_at_end,
      save_every: self.save_every,
      is_headless: self.is_headless,
      is_mcp: !self.is_headless,
      is_window_input_named: self.window_input.is_some(),
      is_draw_hidden: self.is_drawn_hidden(),
      is_preset_named: self.preset.is_some(),
      is_set_named: !self.sets.is_empty(),
      ..GameLaunchOptions::default()
    }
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
