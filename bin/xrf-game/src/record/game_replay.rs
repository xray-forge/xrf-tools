use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::{LoopCommandLog, LoopObserver, LoopSession};

use crate::record::game_recorded_command::GameRecordedCommand;
use crate::record::game_recorder::GameRecorder;
use crate::record::game_recording_header::GameRecordingHeader;
use crate::record::game_recording_line::GameRecordingLine;
use crate::record::game_replay_check::GameReplayCheck;
use crate::record::game_replay_session::GameReplaySession;
use crate::record::game_replay_verdict::GameReplayVerdictSlot;
use crate::state::game_command::GameCommand;
use crate::state::game_level_entry::GameLevelEntry;
use crate::state::game_state::GameState;

/// Recording read back for replay: the session start, commands by tick as recorded and the expected state digests.
pub struct GameReplay {
  header: GameRecordingHeader,
  commands: Vec<(u64, GameRecordedCommand)>,
  end: u64,
  digests: BTreeMap<u64, String>,
}

impl GameReplay {
  /// Reads the header of the recording in `file`, which says what a replay opens.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not read, does not begin with a header, or has another format or tick rate.
  pub fn read_header(file: &Path) -> XrfResult<GameRecordingHeader> {
    let mut lines = Self::read_lines(file)?;

    Self::take_header(file, &mut lines)
  }

  /// Reads the whole recording in `file`.
  ///
  /// # Errors
  ///
  /// Returns an error for a header this build cannot replay, an unreadable line, or lines out of tick order.
  pub fn read(file: &Path) -> XrfResult<Self> {
    let mut lines = Self::read_lines(file)?;
    let header: GameRecordingHeader = Self::take_header(file, &mut lines)?;
    let mut commands: Vec<(u64, GameRecordedCommand)> = Vec::new();
    let mut end: u64 = 0;
    let mut digests: BTreeMap<u64, String> = BTreeMap::new();

    for line in lines {
      match line? {
        GameRecordingLine::Header(_) => {
          return Err(XrfError::new_invalid_error(format!(
            "the recording '{}' holds a second header",
            file.display()
          )));
        }
        GameRecordingLine::Command { tick, command } => {
          if commands.last().is_some_and(|(last, _)| tick < *last) {
            return Err(XrfError::new_invalid_error(format!(
              "the recording '{}' holds a command at tick {tick} after one at a later tick",
              file.display()
            )));
          }

          commands.push((tick, command));
          end = end.max(tick);
        }
        GameRecordingLine::Digest { tick, digest } => {
          digests.insert(tick, digest);
          // A recording cut short has no end line: it ends at its last digest then.
          end = end.max(tick);
        }
        GameRecordingLine::End { tick } => end = end.max(tick),
      }
    }

    log::info!(
      "Recording '{}' read: {} commands and {} state digests to tick {end}",
      file.display(),
      commands.len(),
      digests.len(),
    );

    Ok(Self {
      header,
      commands,
      end,
      digests,
    })
  }

  pub fn get_header(&self) -> &GameRecordingHeader {
    &self.header
  }

  /// Returns the end tick of the recording.
  pub fn get_end(&self) -> u64 {
    self.end
  }

  /// Converts the replay into a loop session that checks each digest on the way, building each level it enters with
  /// `load` now, as the loop thread that replays it builds none, with the verdict its check sets at the end. With
  /// `recorder`, the replay is recorded again to its end, and a digest that parts from the recording is expected
  /// rather than an error.
  ///
  /// # Errors
  ///
  /// Returns `load`'s error for a level that does not build, or an error for commands out of tick order.
  pub fn into_session(
    self,
    mut load: impl FnMut(&str) -> XrfResult<GameLevelEntry>,
    recorder: Option<GameRecorder>,
  ) -> XrfResult<GameReplaySession> {
    let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

    for (tick, command) in self.commands {
      log.push(tick, command.into_command(&mut load)?)?;
    }

    log.end_at(self.end);

    let check: GameReplayCheck = GameReplayCheck::new(self.digests, self.end);
    let verdict: GameReplayVerdictSlot = check.share_verdict();
    let observer: Box<dyn LoopObserver<GameState>> = match recorder {
      // The log's end, past its last command, so the recording again holds every command replayed.
      Some(recorder) => Box::new((check.recorded_again(), recorder.ending_at(log.get_end()))),
      None => Box::new(check),
    };

    Ok(GameReplaySession {
      session: LoopSession {
        replay: Some(log),
        observer: Some(observer),
        ..LoopSession::default()
      },
      verdict,
    })
  }

  /// Returns the recording lines in `file`, each read lazily.
  fn read_lines(file: &Path) -> XrfResult<impl Iterator<Item = XrfResult<GameRecordingLine>> + use<>> {
    let name: String = file.display().to_string();
    let reader: BufReader<File> = BufReader::new(File::open(file).map_err(|error| {
      XrfError::new_io_error(format!("the recording '{name}' cannot be read: {error}"), error.kind())
    })?);

    Ok(
      reader
        .lines()
        .enumerate()
        .filter(|(_, line)| line.as_ref().map_or(true, |line| !line.trim().is_empty()))
        .map(move |(index, line)| {
          let line: String = line.map_err(|error| {
            XrfError::new_io_error(format!("the recording '{name}' does not read: {error}"), error.kind())
          })?;

          serde_json::from_str::<GameRecordingLine>(&line).map_err(|error| {
            XrfError::new_invalid_error(format!(
              "line {} of the recording '{name}' is not a recording's: {error}",
              index + 1
            ))
          })
        }),
    )
  }

  /// Takes the first line as the header and checks that this build can replay it.
  fn take_header(
    file: &Path,
    lines: &mut impl Iterator<Item = XrfResult<GameRecordingLine>>,
  ) -> XrfResult<GameRecordingHeader> {
    let Some(GameRecordingLine::Header(header)) = lines.next().transpose()? else {
      return Err(XrfError::new_invalid_error(format!(
        "the recording '{}' does not begin with a header",
        file.display()
      )));
    };

    header.check()?;

    Ok(header)
  }
}
