use std::ops::Range;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::LoopRoundTrip;
use xrf_game_save::{SaveFile, SaveStore};
use xrf_game_serialization::{FieldDigests, StateReadNote, StateSerialize};
use xrf_game_state::{GameSaved, GameState, GameStateDigest};

use crate::save::file::game_save_codec::GameSaveCodec;
use crate::save::file::game_save_load::GameSaveLoad;

/// Save-load check of a replay (`--save-every`). Every `every` ticks the state is written as a save file in memory and
/// loaded back in its own place, into fresh caches, as a new process loads it. The replay's later digests then show
/// whether the loaded game goes on the same.
///
/// A round trip passes when the file reads, nothing was skipped, defaulted or dropped, the origin matches, and the
/// digest is the same. A failure keeps the save beside the recording and faults the loop.
pub(crate) struct GameSaveRoundTrip {
  /// Period of the round trips in ticks.
  every: u64,
  /// Number of round trips planned up to the replay's end; later ticks have no digests to compare.
  planned: u64,
  /// Number of round trips done.
  done: u64,
  codec: GameSaveCodec,
  /// Recording replayed; the save of a failed round trip is kept beside it.
  recording: PathBuf,
}

impl GameSaveRoundTrip {
  /// Maximum number of fields a failure names.
  const LISTED_FIELDS: usize = 8;

  /// Plans a round trip every `every` ticks over the replay of `recording`. `parts` are the tick ranges of the replay's
  /// parts, and `codec` writes the saves.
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

  /// Returns the number of round trips planned.
  pub(crate) fn count(&self) -> u64 {
    self.planned
  }

  /// Returns the path of the save kept when the round trip at `tick` fails: beside the recording, named after it and
  /// the tick.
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

  /// Loads the save file `bytes`, written at `tick`, into `state`. Refuses another tick, another origin, and a read
  /// that skipped, defaulted or dropped anything. The caches are cleared first, so the load is a cold one.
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

  /// Checks that the state at `tick` still has the digest `before` after the load.
  fn compare(tick: u64, state: &GameState, before: GameStateDigest) -> XrfResult<()> {
    let after: GameStateDigest = GameStateDigest::of(tick, state);

    if after == before {
      return Ok(());
    }

    Err(XrfError::invalid(format!(
      "the state loaded digests {after} where the state saved digested {before}"
    )))
  }

  /// Describes the first fields in which `state` differs from the save file `bytes`; empty when none differ or the save
  /// does not read.
  fn find_parted_fields(state: &mut GameState, bytes: &[u8]) -> String {
    let Ok(file) = SaveFile::decode(bytes) else {
      return String::new();
    };
    let Ok((saved, _)): XrfResult<(GameSaved, Vec<StateReadNote>)> = state.read_saved(&file.body) else {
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

  /// Writes the save file `bytes` of the round trip that failed at `tick`, and describes the path or the failure.
  fn keep(&self, tick: u64, bytes: &[u8]) -> String {
    let path: PathBuf = self.get_kept_path(tick);

    match xrf_fs::write(&path, bytes) {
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
