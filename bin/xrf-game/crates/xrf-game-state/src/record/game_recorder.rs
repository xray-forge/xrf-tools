use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_loop::{LoopObserver, LoopStepper};
use xrf_text::UrlBase64;

use crate::record::game_recorded_command::GameRecordedCommand;
use crate::record::game_recorded_digest::GameRecordedDigest;
use crate::record::game_recorder_end::GameRecorderEnd;
use crate::record::game_recording_file::GameRecordingFile;
use crate::record::game_recording_line::GameRecordingLine;
use crate::save::game_save_codec::GameSaveCodec;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::digest::game_state_digests::GameStateDigests;
use crate::state::game_command::GameCommand;
use crate::state::game_state::GameState;

/// Recorder that writes a session to its file as the loop steps it: the header naming the state's fields, the save it
/// started from, if any, each command with its tick, a state digest with its fields' values at an interval, each load
/// with the state it put in place as a whole save file, and the end tick on drop or at the tick it ends at. Data is
/// flushed at each digest, so a crash loses at most a second. A write failure ends the recording with one log line
/// while the game plays on.
pub(crate) struct GameRecorder {
  file: GameRecordingFile,
  /// The state's fields the header names, whose values each digest line holds in this order.
  fields: Vec<String>,
  /// Writes the state a load put in place.
  codec: GameSaveCodec,
  /// Current session tick.
  tick: u64,
  /// Loads recorded, the save the session started from aside.
  loads: usize,
  /// Where the recording ends: the tick, once as many loads as given are recorded; `None` to record until dropped.
  end: Option<GameRecorderEnd>,
  commands: usize,
  digests: usize,
  /// Longest digest time spent on the loop thread between two ticks.
  slowest_digest: Duration,
}

impl GameRecorder {
  /// Creates a recorder writing to `file` the session of `state`, with the header naming its fields and the rules it
  /// opened with, which keeps a load as `codec` writes the state it put in place.
  ///
  /// # Errors
  ///
  /// Returns an error when the header is not written.
  pub(crate) fn open(mut file: GameRecordingFile, codec: GameSaveCodec, state: &GameState) -> XrfResult<Self> {
    let fields: Vec<String> = GameStateDigests::of(0, state).list_fields();

    file.write_header(fields.clone(), state.rules)?;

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

  /// Ends the recording once the loop reaches `end`, its last digest written: a replay recorded again stops where its
  /// recording did, while the game plays on.
  pub(crate) fn ending_at(mut self, end: GameRecorderEnd) -> Self {
    self.end = Some(end);

    self
  }

  /// Records the state a session from a save starts from, at tick `tick`, as a load before its first step, from which
  /// its replay opens. It counts no load: a replay recorded again opens from it too.
  pub(crate) fn record_start(&mut self, tick: u64, state: &GameState) {
    if let Some(bytes) = self.record_load(0, tick, state, "Started from") {
      log::info!("Recorded the save the session started from, at tick {tick}, {bytes} bytes");
    }
  }

  /// Writes the load at tick `from` of `state`, now at tick `to`, as the save named `name`, returning its size in
  /// bytes; `None` when the recording has ended, or ends here as the save is not written.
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

  /// Writes `line`; on failure ends the recording and logs the reason.
  fn record(&mut self, line: &GameRecordingLine) {
    if let Err(error) = self.file.write(line) {
      self.stop(&format!("its file not written: {error}"));
    }
  }

  /// Ends the recording at the current tick for `reason`, logged; nothing is recorded after.
  fn stop(&mut self, reason: &str) {
    log::error!(
      "The recording '{}' ended at tick {}, {reason}",
      self.file.get_path().display(),
      self.tick
    );
    self.file.close();
  }

  /// Returns whether the recording reached the end it was given.
  fn is_at_end(&self) -> bool {
    self.end
      == Some(GameRecorderEnd {
        tick: self.tick,
        loads: self.loads,
      })
  }

  /// Ends the recording at the current tick; nothing is recorded after.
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
        command: GameRecordedCommand::of(command),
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
