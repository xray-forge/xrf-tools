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
}

impl GameLaunchOptions<'_> {
  /// Returns why these options cannot go together, if so: a replay recorded again into its own file, a save, spawn,
  /// mode or seed beside a replay, which takes them from its recording; a spawn or seed beside a save, which names its
  /// own; saves loaded back every no tick, or beside a replay recorded again, whose partings are expected; a replay's
  /// option with no replay; or a seed, record or pause with no game started.
  pub fn check(&self) -> Option<String> {
    match self.replay {
      Some(replay) => self.check_replay(replay),
      None => self.check_without_replay(),
    }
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
