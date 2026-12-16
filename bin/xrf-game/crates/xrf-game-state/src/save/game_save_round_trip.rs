use std::fs;
use std::ops::Range;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};
use xrf_game_archive::{Archived, FieldDigests, StateKeys, StateReadNote};
use xrf_game_loop::LoopRoundTrip;
use xrf_game_save::{SaveFile, SaveStore};

use crate::save::game_save_codec::GameSaveCodec;
use crate::save::game_save_load::GameSaveLoad;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;

/// The heavy check of saving (`--save-every`), after Factorio's save-load tests: every `every` ticks of a replay to its
/// end, through each part a load of its recording starts, the state is written as a whole save file in memory, read
/// back and loaded in its own place between two ticks into fresh caches, as a new process loads it, and the replay's
/// digests from there on tell whether the loaded game steps on as the saved one would have. A load passes only whole:
/// the file reads back, the reader skips, defaults and drops nothing, the save names the game's own origin, and the
/// state loaded digests as the state saved. A failed one keeps its file beside the recording, to be loaded and looked
/// at, and faults the loop, so a check exiting at the replay's end fails.
pub(crate) struct GameSaveRoundTrip {
  /// Ticks from one round trip to the next, at each tick they divide.
  every: u64,
  /// How many round trips the replay's parts hold, past which no digest tells how the game stepped on.
  planned: u64,
  /// How many ran.
  done: u64,
  codec: GameSaveCodec,
  /// The recording replayed, beside which a failed round trip's save is kept.
  recording: PathBuf,
}

impl GameSaveRoundTrip {
  /// The most fields a failed round trip names.
  const LISTED_FIELDS: usize = 8;

  /// Plans a round trip every `every` ticks over the replay of `recording`, whose parts step over the ticks of `parts`,
  /// each from the tick it starts at to the tick it ends at, saving as `codec` does.
  pub(crate) fn new(every: u64, parts: &[Range<u64>], codec: GameSaveCodec, recording: PathBuf) -> Self {
    let planned: u64 = parts
      .iter()
      .map(|part| {
        let reached: u64 = part.end.checked_div(every).unwrap_or(0);
        let started: u64 = part.start.checked_div(every).unwrap_or(0);

        reached.saturating_sub(started)
      })
      .sum();

    Self {
      every,
      planned,
      done: 0,
      codec,
      recording,
    }
  }

  /// Returns how many round trips the replay runs to its end.
  pub(crate) fn count(&self) -> u64 {
    self.planned
  }

  /// Returns where the save of a round trip failed at `tick` is kept: beside the recording, named after it and the tick.
  pub(crate) fn get_kept_path(&self, tick: u64) -> PathBuf {
    let stem: String = self
      .recording
      .file_stem()
      .map_or_else(|| String::from("recording"), |stem| stem.to_string_lossy().into_owned());

    self
      .recording
      .with_file_name(format!("{stem}.tick-{tick}.{}", SaveStore::EXTENSION))
  }

  /// Returns whether a round trip runs at `tick`.
  fn is_due(&self, tick: u64) -> bool {
    self.done < self.planned && tick > 0 && tick.checked_rem(self.every) == Some(0)
  }

  /// Reads the save file `bytes` written at `tick` back and loads it in place of `state`, refusing what does not come
  /// back whole: another tick, another origin, or a read that skipped, defaulted or dropped anything. The load reads
  /// into fresh caches, as a load in a new process does, so the replay on from it checks a cold load. The digest is
  /// compared after (`compare`), from the state before the save to the state loaded.
  fn load(&self, tick: u64, state: &mut GameState, bytes: &[u8]) -> XrfResult<()> {
    state.caches.clear();

    let load: GameSaveLoad = self.codec.load(tick, state, bytes)?;

    if let Some(difference) = load.differences.first() {
      return Err(XrfError::invalid(format!(
        "the save names another origin than the game that wrote it: {difference}"
      )));
    }

    if let Some(note) = load.notes.first() {
      return Err(XrfError::invalid(format!(
        "the state did not read back whole, {} notes, the first: {note}",
        load.notes.len()
      )));
    }

    Ok(())
  }

  /// Returns why the state at `tick` after the load is not the state saved, digested `before`, if it is not.
  fn compare(tick: u64, state: &GameState, before: GameStateDigest) -> XrfResult<()> {
    let after: GameStateDigest = GameStateDigest::of(tick, state);

    if after == before {
      return Ok(());
    }

    Err(XrfError::invalid(format!(
      "the state loaded digests {after} where the state saved digested {before}"
    )))
  }

  /// Returns which fields `state` parts in from the state the save file `bytes` holds, the first few by path, or an
  /// empty text where it parts in none or the save does not read.
  fn find_parted_fields(state: &mut GameState, bytes: &[u8]) -> String {
    let Ok(file) = SaveFile::decode(bytes) else {
      return String::new();
    };
    let keys: StateKeys<'_> = state.static_data.get_state_keys();
    let Ok((saved, _)): XrfResult<(GameSaved, Vec<StateReadNote>)> =
      GameSaved::decode(&file.body, &keys, state.caches.hit_boxes_mut())
    else {
      return String::new();
    };
    let mut written: FieldDigests = FieldDigests::default();
    let mut loaded: FieldDigests = FieldDigests::default();

    saved.write(&mut written);
    state.write_saved(&mut loaded);

    let parted: Vec<&str> = written.find_differences(&loaded);

    match parted.len() {
      0 => String::new(),
      count => format!(
        "; it parts in {count} fields: {}",
        parted[..count.min(Self::LISTED_FIELDS)].join(", ")
      ),
    }
  }

  /// Keeps the save file `bytes` of a round trip failed at `tick`, returning where it went or why it did not.
  fn keep(&self, tick: u64, bytes: &[u8]) -> String {
    let path: PathBuf = self.get_kept_path(tick);

    match fs::write(&path, bytes) {
      Ok(()) => format!("its save is kept at {}", path.display()),
      Err(error) => format!("its save was not kept at {}: {error}", path.display()),
    }
  }
}

impl LoopRoundTrip<GameState> for GameSaveRoundTrip {
  fn round_trip(&mut self, tick: u64, state: &mut GameState) -> XrfResult<()> {
    if !self.is_due(tick) {
      return Ok(());
    }

    let started: Instant = Instant::now();
    let before: GameStateDigest = GameStateDigest::of(tick, state);
    let bytes: Vec<u8> = self
      .codec
      .encode(tick, state, &format!("Round trip at tick {tick}"))
      .map_err(|error| {
        XrfError::invalid(format!(
          "The save-load round trip at tick {tick} wrote no save: {error}"
        ))
      })?;

    if let Err(error) = self
      .load(tick, state, &bytes)
      .and_then(|()| Self::compare(tick, state, before))
    {
      return Err(XrfError::invalid(format!(
        "The save-load round trip at tick {tick} did not load the state saved: {error}{}; {}",
        Self::find_parted_fields(state, &bytes),
        self.keep(tick, &bytes)
      )));
    }

    let taken: Duration = started.elapsed();

    self.done += 1;

    log::debug!(
      "Saved and loaded the state at tick {tick} in memory: {} bytes, {taken:.1?}",
      bytes.len()
    );

    if self.done == self.planned {
      log::info!(
        "The replay's {} save-load round trips, one every {} ticks, the last at tick {tick}, each loaded the state \
         saved, digest {before}",
        self.planned,
        self.every
      );
    }

    Ok(())
  }
}
