use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::{LoopObserver, LoopStepper};

use crate::record::game_recorded_command::GameRecordedCommand;
use crate::record::game_recording_header::GameRecordingHeader;
use crate::record::game_recording_line::GameRecordingLine;
use crate::record::game_state_digest::GameStateDigest;
use crate::state::game_command::GameCommand;
use crate::state::game_state::GameState;

/// Recorder that writes a session to a file as the loop steps it: each command with its tick, a state digest at an
/// interval, and the end tick on drop or at the tick it ends at. Data is flushed at each digest, so a crash loses at
/// most a second. A write failure ends the recording with one log line while the game plays on.
pub struct GameRecorder {
  file: PathBuf,
  /// Output file writer; `None` once the recording ended.
  writer: Option<BufWriter<File>>,
  /// Current session tick.
  tick: u64,
  /// Tick the recording ends at; `None` to record until dropped.
  end: Option<u64>,
  commands: usize,
  digests: usize,
  /// Longest digest time spent on the loop thread between two ticks.
  slowest_digest: Duration,
}

impl GameRecorder {
  /// Creates a recording in `file`, with its folder, of a session starting as `header` says.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be created or written.
  pub fn create(file: &Path, header: &GameRecordingHeader) -> XrfResult<Self> {
    let describe = |error: std::io::Error| {
      XrfError::new_io_error(
        format!("the recording '{}' cannot be written: {error}", file.display()),
        error.kind(),
      )
    };

    if let Some(directory) = file.parent().filter(|directory| !directory.as_os_str().is_empty()) {
      std::fs::create_dir_all(directory).map_err(describe)?;
    }

    let mut recorder: Self = Self {
      file: file.to_path_buf(),
      writer: Some(BufWriter::new(File::create(file).map_err(describe)?)),
      tick: 0,
      end: None,
      commands: 0,
      digests: 0,
      slowest_digest: Duration::ZERO,
    };

    recorder
      .write(&GameRecordingLine::Header(header.clone()))
      .map_err(describe)?;
    log::info!("Recording the session to '{}'", file.display());

    Ok(recorder)
  }

  /// Ends the recording once the loop reaches `tick`, its last digest written: a replay recorded again stops where its
  /// recording did, while the game plays on.
  pub fn ending_at(mut self, tick: u64) -> Self {
    self.end = Some(tick);

    self
  }

  /// Writes `line` and flushes to disk for every line except a command.
  fn write(&mut self, line: &GameRecordingLine) -> std::io::Result<()> {
    let Some(writer) = &mut self.writer else {
      return Ok(());
    };

    serde_json::to_writer(&mut *writer, line)?;
    writer.write_all(b"\n")?;

    if matches!(line, GameRecordingLine::Command { .. }) {
      return Ok(());
    }

    writer.flush()
  }

  /// Writes `line`; on failure ends the recording and logs the reason.
  fn record(&mut self, line: &GameRecordingLine) {
    if let Err(error) = self.write(line) {
      log::error!(
        "The recording '{}' ended at tick {}, its file not written: {error}",
        self.file.display(),
        self.tick
      );
      self.writer = None;
    }
  }

  /// Ends the recording at the current tick; nothing is recorded after.
  fn end(&mut self) {
    if self.writer.is_none() {
      return;
    }

    self.record(&GameRecordingLine::End { tick: self.tick });

    if self.writer.take().is_none() {
      return;
    }

    if let Some(end) = self.end.filter(|end| self.tick < *end) {
      log::warn!(
        "The recording '{}' stopped at tick {}, short of the replay's end at tick {end}",
        self.file.display(),
        self.tick
      );
    }

    log::info!(
      "Recorded {} commands and {} state digests over {} ticks to '{}', the slowest digest in {:.1?}",
      self.commands,
      self.digests,
      self.tick,
      self.file.display(),
      self.slowest_digest
    );
  }
}

impl LoopObserver<GameState> for GameRecorder {
  fn on_commands(&mut self, tick: u64, commands: &[GameCommand]) {
    if self.writer.is_none() {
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
    if self.writer.is_none() {
      return;
    }

    self.tick = stepper.get_time().tick;

    if self.tick.is_multiple_of(GameStateDigest::INTERVAL) {
      let started: Instant = Instant::now();
      let digest: GameStateDigest = GameStateDigest::of(self.tick, stepper.get_state());

      self.slowest_digest = self.slowest_digest.max(started.elapsed());
      self.digests += 1;
      self.record(&GameRecordingLine::Digest {
        tick: self.tick,
        digest: digest.to_string(),
      });
    }

    if self.end == Some(self.tick) {
      self.end();
    }
  }
}

impl Drop for GameRecorder {
  fn drop(&mut self) {
    self.end();
  }
}
