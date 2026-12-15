/// Which of the game's start options a start names, read from the bridge's `game_start` or the game's own command line,
/// so both refuse the same contradictions in the same words: the one place those rules live.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GameLaunchOptions<'a> {
  /// Whether a spawn is started at once.
  pub is_spawn_named: bool,
  /// Whether a save file is opened at once, its spawn and seed its own.
  pub is_load_named: bool,
  /// Whether a movement mode is named.
  pub is_mode_named: bool,
  /// Whether a seed is named.
  pub is_seed_named: bool,
  /// Recording replayed.
  pub replay: Option<&'a str>,
  /// File recorded to.
  pub record: Option<&'a str>,
  /// Whether the game starts held.
  pub is_paused: bool,
  /// Whether the replay's ticks step back to back.
  pub is_fast_forward: bool,
  /// Whether the game exits at the replay's end.
  pub is_exit_at_end: bool,
  /// Ticks between two saves loaded back in memory while replaying.
  pub save_every: Option<u64>,
  /// Whether the run replays with no window, settings or endpoint.
  pub is_headless: bool,
  /// Whether a bridge serves the run over standard input and output.
  pub is_mcp: bool,
  /// Whether the run listens for a bridge to attach.
  pub is_listen: bool,
  /// Whether window input is named, on or off.
  pub is_window_input_named: bool,
  /// Whether the window is drawn while hidden.
  pub is_draw_hidden: bool,
  /// Whether a preset is named.
  pub is_preset_named: bool,
  /// Whether a run setting is named.
  pub is_set_named: bool,
  /// Whether the compiled shaders are exported.
  pub is_export_shaders: bool,
}

impl GameLaunchOptions<'_> {
  /// Returns why these options cannot go together, if so: a headless run beside what only a window, a bridge or the
  /// settings serve, or with no replay run to its end; a replay recorded again into its own file, a save, spawn, mode
  /// or seed beside a replay, which takes them from its recording; a spawn or seed beside a save, which names its own;
  /// saves loaded back every no tick, or beside a replay recorded again, whose partings are expected; a replay's option
  /// with no replay; or a seed, record or pause with no game started.
  pub fn check(&self) -> Option<String> {
    self.check_headless().or_else(|| match self.replay {
      Some(replay) => self.check_replay(replay),
      None => self.check_without_replay(),
    })
  }

  /// Returns why a headless run cannot go with the other options, if it is one and they conflict: an option of a
  /// window, a bridge, the settings or a pause, which a run that replays to its end with nothing presenting it has
  /// none of, or a missing replay or end.
  fn check_headless(&self) -> Option<String> {
    if !self.is_headless {
      return None;
    }

    let refused: Option<String> = [
      ("mcp", "it serves no bridge", self.is_mcp),
      ("listen", "it serves no bridge", self.is_listen),
      ("paused", "it replays to its end unheld", self.is_paused),
      ("window_input", "it opens no window", self.is_window_input_named),
      ("draw_hidden", "it opens no window", self.is_draw_hidden),
      ("preset", "it reads no settings", self.is_preset_named),
      ("set", "it reads no settings", self.is_set_named),
      ("export_shaders", "it draws nothing", self.is_export_shaders),
    ]
    .into_iter()
    .find(|(_, _, is_named)| *is_named)
    .map(|(name, reason, _)| format!("'{name}' cannot go with 'headless': {reason}"));

    if refused.is_some() {
      return refused;
    }

    if self.replay.is_none() {
      return Some(String::from("'headless' is of a replay: name its 'replay' too"));
    }

    (!self.is_exit_at_end).then(|| String::from("'headless' runs a replay to its end: name its 'exit_at_end' too"))
  }

  /// Returns why a replay of `replay` conflicts with the other options, if it does.
  fn check_replay(&self, replay: &str) -> Option<String> {
    if self.record == Some(replay) {
      return Some(String::from(
        "'replay' and 'record' name the same file: a replay is recorded again into a new file",
      ));
    }

    if self.save_every == Some(0) {
      return Some(String::from("'save_every' counts ticks from 1"));
    }

    if self.save_every.is_some() && self.record.is_some() {
      return Some(String::from(
        "'save_every' cannot go with 'record': a replay recorded again takes any digest, so its saves would prove \
         nothing",
      ));
    }

    if self.is_load_named {
      return Some(String::from(
        "'load' cannot go with 'replay': a replay starts as its recording did",
      ));
    }

    [
      ("spawn", self.is_spawn_named),
      ("mode", self.is_mode_named),
      ("seed", self.is_seed_named),
    ]
    .into_iter()
    .find(|(_, is_named)| *is_named)
    .map(|(name, _)| {
      format!("'{name}' cannot go with 'replay': a replay takes its spawn, seed and mode from its recording")
    })
  }

  /// Returns why an option given with no replay needs one, or a game started at once, or names what a save names, if
  /// so.
  fn check_without_replay(&self) -> Option<String> {
    if self.is_load_named {
      let named: Option<String> = [
        ("spawn", "its spawn", self.is_spawn_named),
        ("seed", "its seed", self.is_seed_named),
      ]
      .into_iter()
      .find(|(_, _, is_named)| *is_named)
      .map(|(name, own, _)| format!("'{name}' cannot go with 'load': the save names {own}"));

      if named.is_some() {
        return named;
      }
    }

    let replays: Option<String> = [
      ("fast_forward", self.is_fast_forward),
      ("exit_at_end", self.is_exit_at_end),
      ("save_every", self.save_every.is_some()),
    ]
    .into_iter()
    .find(|(_, is_named)| *is_named)
    .map(|(name, _)| format!("'{name}' is of a replay: name its 'replay' too"));

    if replays.is_some() || self.is_spawn_named || self.is_load_named {
      return replays;
    }

    [
      ("seed", self.is_seed_named),
      ("record", self.record.is_some()),
      ("paused", self.is_paused),
    ]
    .into_iter()
    .find(|(_, is_named)| *is_named)
    .map(|(name, _)| format!("'{name}' is of the game started at once: name its 'spawn' or 'load' too"))
  }
}
