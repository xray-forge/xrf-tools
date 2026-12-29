use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_loop::{LoopObserver, LoopStepper};
use xrf_game_state::{GameCommand, GameState, GameStateDigest, GameStateDigests};
use xrf_text::UrlBase64;

use crate::save::file::game_save_codec::GameSaveCodec;
use crate::session::record::game_recorded_digest::GameRecordedDigest;
use crate::session::record::game_recorded_level::GameRecordedLevel;
use crate::session::record::game_recorder_end::GameRecorderEnd;
use crate::session::record::game_recording_file::GameRecordingFile;
use crate::session::record::game_recording_line::GameRecordingLine;

/// Recorder of a session as the loop steps it. It writes the header, the save the session started from, each command, a
/// state digest at an interval, each load with its state as a save file, and the end tick.
///
/// Data is flushed at each digest, so a crash loses at most a second. A write failure is logged and ends the recording,
/// while the game plays on.
pub(crate) struct GameRecorder {
  file: GameRecordingFile,
  /// Fields named by the header, in the order each digest line holds their values.
  fields: Vec<String>,
  /// Codec that writes the state of each load.
  codec: GameSaveCodec,
  /// Current session tick.
  tick: u64,
  /// Number of loads recorded, without the save the session started from.
  loads: usize,
  /// End of the recording; `None` to record until dropped.
  end: Option<GameRecorderEnd>,
  commands: usize,
  digests: usize,
  /// Longest time a digest took on the loop's thread.
  slowest_digest: Duration,
}

impl GameRecorder {
  /// Creates a recorder that writes the session of `state` to `file`, starting with the header. `codec` writes the
  /// state of each load.
  ///
  /// # Errors
  ///
  /// Returns an error when the header is not written.
  pub(crate) fn open(mut file: GameRecordingFile, codec: GameSaveCodec, state: &GameState) -> XrfResult<Self> {
    let fields: Vec<String> = GameStateDigests::of(0, state).list_fields();

    file.write_header(fields.clone(), state.rules.clone())?;

    Ok(Self {
      file,
      fields,
      codec,
      tick: 0,
      loads: 0,
      end: None,
      commands: 0,
      digests: 0,
      slowest_digest: Duration::ZERO,
    })
  }

  /// Sets the `end` of the recording, after its last digest. A replay recorded again stops where its recording did,
  /// while the game plays on.
  pub(crate) fn ending_at(mut self, end: GameRecorderEnd) -> Self {
    self.end = Some(end);

    self
  }

  /// Records the save a session starts from, `state` at `tick`, as a load before its first step. It is not counted as a
  /// load, as a replay recorded again starts from it too.
  pub(crate) fn record_start(&mut self, tick: u64, state: &GameState) {
    if let Some(bytes) = self.record_load(0, tick, state, "Started from") {
      log::info!("Recorded the save the session started from, at tick {tick}, {bytes} bytes");
    }
  }

  /// Writes the load at tick `from` of `state`, now at tick `to`, as the save `name`, and returns its size in bytes.
  /// Returns `None` when the recording has ended, or ends here because the save was not written.
  fn record_load(&mut self, from: u64, to: u64, state: &GameState, name: &str) -> Option<usize> {
    if !self.file.is_open() {
      return None;
    }

    match self.codec.encode(to, state, name) {
      Ok(save) => {
        self.record(&GameRecordingLine::Load {
          tick: from,
          to,
          save: UrlBase64::encode(&save),
        });
        self.tick = to;

        Some(save.len())
      }
      Err(error) => {
        self.stop(&format!(
          "the state a load put in place at tick {from} not written: {error}"
        ));

        None
      }
    }
  }

  /// Writes `line`; a failure is logged and ends the recording.
  fn record(&mut self, line: &GameRecordingLine) {
    if let Err(error) = self.file.write(line) {
      self.stop(&format!("its file not written: {error}"));
    }
  }

  /// Ends the recording at the current tick and logs the `reason`.
  fn stop(&mut self, reason: &str) {
    log::error!(
      "The recording '{}' ended at tick {}, {reason}",
      self.file.get_path().display(),
      self.tick
    );
    self.file.close();
  }

  /// Returns whether the recording reached its set end.
  fn is_at_end(&self) -> bool {
    self.end
      == Some(GameRecorderEnd {
        tick: self.tick,
        loads: self.loads,
      })
  }

  /// Ends the recording at the current tick.
  fn end(&mut self) {
    if !self.file.is_open() {
      return;
    }

    self.record(&GameRecordingLine::End { tick: self.tick });

    if !self.file.close() {
      return;
    }

    if let Some(end) = self.end.filter(|end| self.loads < end.loads || self.tick < end.tick) {
      log::warn!(
        "The recording '{}' stopped at tick {} after {} loads, short of the replay's end at tick {} after {}",
        self.file.get_path().display(),
        self.tick,
        self.loads,
        end.tick,
        end.loads
      );
    }

    log::info!(
      "Recorded {} commands, {} state digests and {} loads over {} ticks to '{}', the slowest digest in {:.1?}",
      self.commands,
      self.digests,
      self.loads,
      self.tick,
      self.file.get_path().display(),
      self.slowest_digest
    );
  }
}

impl LoopObserver<GameState> for GameRecorder {
  fn on_commands(&mut self, tick: u64, commands: &[GameCommand]) {
    if !self.file.is_open() {
      return;
    }

    for command in commands {
      self.record(&GameRecordingLine::Command {
        tick,
        command: GameRecordedLevel::record_command(command),
      });
      self.commands += 1;
    }
  }

  fn on_step(&mut self, stepper: &LoopStepper<GameState>) {
    if !self.file.is_open() {
      return;
    }

    self.tick = stepper.get_time().tick;

    if self.tick.is_multiple_of(GameStateDigest::INTERVAL) {
      let started: Instant = Instant::now();
      let digest: GameRecordedDigest =
        GameRecordedDigest::of(&GameStateDigests::of(self.tick, stepper.get_state()), &self.fields);

      self.slowest_digest = self.slowest_digest.max(started.elapsed());
      self.digests += 1;
      self.record(&GameRecordingLine::Digest {
        tick: self.tick,
        fields: digest.format_fields(),
        digest: digest.whole,
      });
    }

    if self.is_at_end() {
      self.end();
    }
  }

  fn on_restore(&mut self, from: u64, stepper: &LoopStepper<GameState>) {
    let to: u64 = stepper.get_time().tick;

    if let Some(bytes) = self.record_load(from, to, stepper.get_state(), &format!("Loaded at tick {from}")) {
      self.loads += 1;
      log::info!("Recorded the load at tick {from} of the state saved at tick {to}, {bytes} bytes");
    }
  }
}

impl Drop for GameRecorder {
  fn drop(&mut self) {
    self.end();
  }
}
