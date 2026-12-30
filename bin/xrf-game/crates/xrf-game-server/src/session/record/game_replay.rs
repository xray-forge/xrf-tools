use std::io::{BufRead, BufReader};
use std::ops::Range;
use std::path::Path;

use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::File;
use xrf_game_loop::{LoopCommandLog, LoopLoggedRestore, LoopObserver, LoopReplay, LoopSession};
use xrf_game_state::{GameCommand, GameState};
use xrf_text::UrlBase64;

use crate::save::file::game_save_codec::GameSaveCodec;
use crate::save::file::game_save_load::GameSaveLoad;
use crate::session::record::game_recorded_digest::GameRecordedDigest;
use crate::session::record::game_recorded_level::{GameRecordedCommand, GameRecordedLevel};
use crate::session::record::game_recorded_load::GameRecordedLoad;
use crate::session::record::game_recorder::GameRecorder;
use crate::session::record::game_recorder_end::GameRecorderEnd;
use crate::session::record::game_recording_header::GameRecordingHeader;
use crate::session::record::game_recording_line::GameRecordingLine;
use crate::session::record::game_replay_check::GameReplayCheck;
use crate::session::record::game_replay_part::GameReplayPart;
use crate::session::record::game_replay_session::GameReplaySession;
use crate::session::record::game_replay_verdict::GameReplayVerdictSlot;

/// Recording read for a replay: the start of the session, its commands and digests by tick, then each load with what
/// followed it.
pub struct GameReplay {
  header: GameRecordingHeader,
  /// Save file the session started from, until taken; `None` for a new game.
  saved: Option<Vec<u8>>,
  /// Part from the session's start to its first load or its end.
  first: GameReplayPart,
  loads: Vec<GameRecordedLoad>,
  end: u64,
}

impl GameReplay {
  /// Reads the header of the recording in `file`.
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
  /// Returns an error for a header this build cannot replay, an unreadable line, lines out of tick order in a part, a
  /// digest with another value count than the header, a save that is not Base64, or a header naming the level of a save
  /// that the recording lacks, as one cut off before its save does.
  pub(crate) fn read(file: &Path) -> XrfResult<Self> {
    let mut lines = Self::read_lines(file)?;
    let header: GameRecordingHeader = Self::take_header(file, &mut lines)?;
    // Set by a load before the first step, when the session started from a save.
    let mut saved: Option<Vec<u8>> = None;
    let mut first: GameReplayPart = GameReplayPart::default();
    let mut loads: Vec<GameRecordedLoad> = Vec::new();
    let mut end: u64 = 0;

    for line in lines {
      let is_first: bool = loads.is_empty();
      // Lines after a load belong to its part.
      let part: &mut GameReplayPart = loads.last_mut().map_or(&mut first, |load| &mut load.after);

      match line? {
        GameRecordingLine::Header(_) => {
          return Err(XrfError::invalid(format!(
            "the recording '{}' holds a second header",
            file.display()
          )));
        }
        GameRecordingLine::Command { tick, command } => {
          if part.commands.last().is_some_and(|(last, _)| tick < *last) || tick < part.start {
            return Err(XrfError::invalid(format!(
              "the recording '{}' holds a command at tick {tick} after one at a later tick",
              file.display()
            )));
          }

          part.commands.push((tick, command));
          end = end.max(tick);
        }
        GameRecordingLine::Digest { tick, digest, fields } => {
          let recorded: GameRecordedDigest = GameRecordedDigest::read(digest, &fields)
            .and_then(|recorded| {
              if recorded.fields.len() == header.fields.len() {
                Ok(recorded)
              } else {
                Err(XrfError::invalid(format!(
                  "it holds {} field values where the header names {} fields",
                  recorded.fields.len(),
                  header.fields.len()
                )))
              }
            })
            .map_err(|error| {
              XrfError::invalid(format!(
                "the recording '{}' holds a digest at tick {tick} that does not read: {error}",
                file.display()
              ))
            })?;

          part.digests.insert(tick, recorded);
          // A recording cut short has no end line, so it ends at its last digest.
          end = end.max(tick);
        }
        GameRecordingLine::Load { tick, to, save } => {
          let save: Vec<u8> = UrlBase64::decode(&save).map_err(|error| {
            XrfError::invalid(format!(
              "the recording '{}' holds a load at tick {tick} whose save does not read: {error}",
              file.display()
            ))
          })?;

          // A load before the first step is the save the session started from.
          if is_first && tick == 0 && saved.is_none() && part.commands.is_empty() && part.digests.is_empty() {
            saved = Some(save);
            part.start = to;
            end = to;

            continue;
          }

          loads.push(GameRecordedLoad {
            tick,
            save,
            after: GameReplayPart {
              start: to,
              ..GameReplayPart::default()
            },
          });
          // The ticks continue from the save's.
          end = to;
        }
        GameRecordingLine::End { tick } => end = end.max(tick),
      }
    }

    if let (Some(level), None) = (&header.level, &saved) {
      return Err(XrfError::invalid(format!(
        "the recording '{}' starts from a save made on the level '{level}', and holds no save",
        file.display()
      )));
    }

    let parts = || std::iter::once(&first).chain(loads.iter().map(|load| &load.after));

    log::info!(
      "Recording '{}' read: {}{} commands, {} state digests and {} loads, to tick {end}",
      file.display(),
      if saved.is_some() { "from a save, " } else { "" },
      parts().map(|part| part.commands.len()).sum::<usize>(),
      parts().map(|part| part.digests.len()).sum::<usize>(),
      loads.len(),
    );

    Ok(Self {
      header,
      saved,
      first,
      loads,
      end,
    })
  }

  pub(crate) fn get_header(&self) -> &GameRecordingHeader {
    &self.header
  }

  /// Takes the save file the session started from, which must load before the loop starts; `None` for a new game.
  pub(crate) fn take_saved(&mut self) -> Option<Vec<u8>> {
    self.saved.take()
  }

  /// Returns the start tick of the session: 0 for a new game, else the save's.
  pub(crate) fn get_start(&self) -> u64 {
    self.first.start
  }

  /// Returns the end tick of the recording, counted in its last part.
  pub fn get_end(&self) -> u64 {
    self.end
  }

  /// Lists the tick range of each part, from its start to the next load or the recording's end.
  pub(crate) fn list_spans(&self) -> Vec<Range<u64>> {
    let starts = std::iter::once(self.first.start).chain(self.loads.iter().map(|load| load.after.start));
    let ends = self.loads.iter().map(|load| load.tick).chain(std::iter::once(self.end));

    starts.zip(ends).map(|(start, end)| start..end).collect()
  }

  /// Converts the replay into a loop session that checks each digest and repeats each load through `codec`, with the
  /// verdict set at the end. The loop waits for each level it enters, by name. With `recorder` the replay is recorded
  /// again, and differing digests are expected.
  ///
  /// # Errors
  ///
  /// Returns an error for commands out of tick order, or an internal one when the starting save was not taken with
  /// `take_saved`.
  pub(crate) fn into_session(
    self,
    recorder: Option<GameRecorder>,
    codec: &GameSaveCodec,
  ) -> XrfResult<GameReplaySession> {
    if self.saved.is_some() {
      return Err(XrfError::internal(
        "a replay from a save turned into a session before its save was taken to open it",
      ));
    }

    let loads: usize = self.loads.len();
    let mut digests: Vec<BTreeMap<u64, GameRecordedDigest>> = Vec::with_capacity(loads + 1);
    let mut replay: LoopReplay<GameState> = LoopReplay::from(Self::create_log(self.first.commands)?);

    digests.push(self.first.digests);

    for GameRecordedLoad { tick, save, after } in self.loads {
      let log: LoopCommandLog<GameCommand> = Self::create_log(after.commands)?;

      replay.then(tick, Self::create_restore(tick, after.start, save, codec), log)?;
      digests.push(after.digests);
    }

    replay.end_at(self.end);

    let check: GameReplayCheck = GameReplayCheck::of_parts(digests, self.end, self.header.fields);
    let verdict: GameReplayVerdictSlot = check.share_verdict();
    let observer: Box<dyn LoopObserver<GameState>> = match recorder {
      // The end lies past the last command, so the new recording holds every command.
      Some(recorder) => Box::new((
        check.recorded_again(),
        recorder.ending_at(GameRecorderEnd {
          tick: replay.get_end(),
          loads,
        }),
      )),
      None => Box::new(check),
    };

    Ok(GameReplaySession {
      session: LoopSession {
        replay: Some(replay),
        observer: Some(observer),
        ..LoopSession::default()
      },
      verdict,
    })
  }

  /// Creates the loop's log of a part's `commands`; the loop waits for each level by name.
  ///
  /// # Errors
  ///
  /// Returns an error for commands out of tick order.
  fn create_log(commands: Vec<(u64, GameRecordedCommand)>) -> XrfResult<LoopCommandLog<GameCommand>> {
    let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

    for (tick, command) in commands {
      match GameRecordedLevel::read_command(command) {
        Ok(command) => log.push(tick, command)?,
        Err(level) => log.push_awaited(tick, level)?,
      }
    }

    Ok(log)
  }

  /// Creates the load at `tick` of `save`, written at tick `to`. Differences of the save's origin and notes of its read
  /// are only logged, as the later digests show whether the replay still matches.
  fn create_restore(tick: u64, to: u64, save: Vec<u8>, codec: &GameSaveCodec) -> LoopLoggedRestore<GameState> {
    let codec: GameSaveCodec = codec.clone();

    LoopLoggedRestore {
      tick: to,
      load: Box::new(move |state: &mut GameState| {
        let load: GameSaveLoad = codec.load(to, state, &save)?;

        for difference in &load.differences {
          log::warn!("The replayed load at tick {tick} names another origin: {difference}");
        }

        for note in &load.notes {
          log::warn!("The replayed load at tick {tick} read its save tolerantly: {note}");
        }

        Ok(())
      }),
    }
  }

  /// Reads the lines of the recording `file` lazily.
  fn read_lines(file: &Path) -> XrfResult<impl Iterator<Item = XrfResult<GameRecordingLine>> + use<>> {
    let name: String = file.display().to_string();
    let reader: BufReader<File> = BufReader::new(
      File::open(file)
        .map_err(|error| XrfError::io(format!("the recording '{name}' cannot be read: {error}"), error.kind()))?,
    );

    Ok(
      reader
        .lines()
        .enumerate()
        .filter(|(_, line)| line.as_ref().map_or(true, |line| !line.trim().is_empty()))
        .map(move |(index, line)| {
          let line: String = line
            .map_err(|error| XrfError::io(format!("the recording '{name}' does not read: {error}"), error.kind()))?;

          serde_json::from_str::<GameRecordingLine>(&line).map_err(|error| {
            XrfError::invalid(format!(
              "line {} of the recording '{name}' is not a recording's: {error}",
              index + 1
            ))
          })
        }),
    )
  }

  /// Takes the first line as the header, and checks that this build can replay it.
  fn take_header(
    file: &Path,
    lines: &mut impl Iterator<Item = XrfResult<GameRecordingLine>>,
  ) -> XrfResult<GameRecordingHeader> {
    let Some(GameRecordingLine::Header(header)) = lines.next().transpose()? else {
      return Err(XrfError::invalid(format!(
        "the recording '{}' does not begin with a header",
        file.display()
      )));
    };

    header.check()?;

    Ok(header)
  }
}
