use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::LoopRoundTrip;
use xrf_game_objects::{Archived, FieldDigests, StateReadNote};
use xrf_game_save::{SaveCompression, SaveFile, SaveName, SaveStore};

use crate::record::game_state_digest::GameStateDigest;
use crate::save::game_save_context::GameSaveContext;
use crate::save::game_save_load::GameSaveLoad;
use crate::save::game_save_snapshot::GameSaveSnapshot;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;

/// The heavy check of saving (`--save-every`), after Factorio's save-load tests: every `every` ticks of a replay to its
/// end, the state is written as a whole save file in memory, read back and loaded in its own place between two ticks,
/// and the replay's digests from there on tell whether the loaded game steps on as the saved one would have. A load
/// passes only whole: the file reads back, the reader skips, defaults and drops nothing, the save names the game's own
/// origin, and the state loaded digests as the state saved. A failed one keeps its file beside
/// the recording, to be loaded and looked at, and faults the loop, so a check exiting at the replay's end fails.
pub(crate) struct GameSaveRoundTrip {
  /// Ticks from one round trip to the next, the first at this tick.
  pub every: u64,
  /// The last tick a round trip runs at: the replay's end, past which no digest tells how the game stepped on.
  pub until: u64,
  pub context: Arc<GameSaveContext>,
  /// The level the session opened, which the save's origin names.
  pub level: String,
  /// The recording replayed, beside which a failed round trip's save is kept.
  pub recording: PathBuf,
}

impl GameSaveRoundTrip {
  /// The most fields a failed round trip names.
  const LISTED_FIELDS: usize = 8;

  /// Returns how many round trips the replay runs to its end.
  pub(crate) fn count(&self) -> u64 {
    self.until.checked_div(self.every).unwrap_or(0)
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
    tick > 0 && tick <= self.until && tick.checked_rem(self.every) == Some(0)
  }

  /// Writes `state`, standing at `tick`, as the save file a player's save writes, without its thumbnail.
  fn write(&self, tick: u64, state: &GameState) -> XrfResult<Vec<u8>> {
    let snapshot: GameSaveSnapshot = GameSaveSnapshot::of(tick, state);
    let name: SaveName = SaveName::new(&format!("Round trip at tick {tick}"))?;

    SaveFile {
      header: snapshot.create_header(&self.context, &self.level, &name),
      thumbnail: Vec::new(),
      body: snapshot.saved.encode(&self.context.get_keys())?,
    }
    .encode(SaveCompression::default())
  }

  /// Reads the save file `bytes` written at `tick` back and loads it in place of `state`, refusing what does not come
  /// back whole: another tick, another origin, or a read that skipped, defaulted or dropped anything. The digest is
  /// compared after (`compare`), from the state before the save to the state loaded.
  fn load(&self, tick: u64, state: &mut GameState, bytes: &[u8]) -> XrfResult<()> {
    let SaveFile {
      header,
      thumbnail: _,
      body,
    } = SaveFile::decode(bytes)?;

    if header.moment.tick != tick {
      return Err(XrfError::invalid(format!(
        "the save read back stands at tick {} where it was written at {tick}",
        header.moment.tick
      )));
    }

    let load: GameSaveLoad = GameSaveLoad::apply(state, &header, &body, &self.context, &self.level)?;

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
    let (keys, hit_boxes) = state.static_data.get_state_reading();
    let Ok((saved, _)): XrfResult<(GameSaved, Vec<StateReadNote>)> = GameSaved::decode(&file.body, &keys, hit_boxes)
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
    let bytes: Vec<u8> = self.write(tick, state).map_err(|error| {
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

    log::debug!(
      "Saved and loaded the state at tick {tick} in memory: {} bytes, {taken:.1?}",
      bytes.len()
    );

    if tick.saturating_add(self.every) > self.until {
      log::info!(
        "The replay's {} save-load round trips, one every {} ticks to tick {tick}, each loaded the state saved, digest \
         {before}",
        self.count(),
        self.every
      );
    }

    Ok(())
  }
}
