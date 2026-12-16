use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::ops::Range;
use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::{LoopCommandLog, LoopLoggedRestore, LoopObserver, LoopReplay, LoopSession};
use xrf_game_state::{GameCommand, GameLevelEntry, GameState};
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

/// Recording read back for replay: the session start, a new game or the save it opened from, the commands by tick and
/// state digests recorded from it, then each load the session took with those recorded after it.
pub struct GameReplay {
  header: GameRecordingHeader,
  /// The whole save file the session started from, until the session opening the replay takes it; `None` for a new
  /// game.
  saved: Option<Vec<u8>>,
  /// The part from the session's start to its first load or its end.
  first: GameReplayPart,
  loads: Vec<GameRecordedLoad>,
  end: u64,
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
  /// Returns an error for a header this build cannot replay, an unreadable line, lines out of tick order within a part,
  /// a digest holding another count of field values than the header names fields, or a load whose save is not Base64.
  pub(crate) fn read(file: &Path) -> XrfResult<Self> {
    let mut lines = Self::read_lines(file)?;
    let header: GameRecordingHeader = Self::take_header(file, &mut lines)?;
    // A recording starts a new game at its first tick, or a save opened there.
    let mut saved: Option<Vec<u8>> = None;
    let mut first: GameReplayPart = GameReplayPart::default();
    let mut loads: Vec<GameRecordedLoad> = Vec::new();
    let mut end: u64 = 0;

    for line in lines {
      let is_first: bool = loads.is_empty();
      // Lines after a load are its part's.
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
          // A recording cut short has no end line: it ends at its last digest then.
          end = end.max(tick);
        }
        GameRecordingLine::Load { tick, to, save } => {
          let save: Vec<u8> = UrlBase64::decode(&save).map_err(|error| {
            XrfError::invalid(format!(
              "the recording '{}' holds a load at tick {tick} whose save does not read: {error}",
              file.display()
            ))
          })?;

          // A load before the first step opens the session from its save, as a recording from a save starts.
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
          // The ticks run on from the load's.
          end = to;
        }
        GameRecordingLine::End { tick } => end = end.max(tick),
      }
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

  /// Takes the whole save file the session started from, which the session opening the replay loads before the loop
  /// starts; `None` for a session started as a new game.
  pub(crate) fn take_saved(&mut self) -> Option<Vec<u8>> {
    self.saved.take()
  }

  /// Returns the tick the session starts at: 0 for a new game, else the tick of the save it opened.
  pub(crate) fn get_start(&self) -> u64 {
    self.first.start
  }

  /// Returns the end tick of the recording, in its last part.
  pub fn get_end(&self) -> u64 {
    self.end
  }

  /// Lists the ticks each part steps over: from the tick it starts at to the tick it ends at, the next part's load or
  /// the recording's end.
  pub(crate) fn list_spans(&self) -> Vec<Range<u64>> {
    let starts = std::iter::once(self.first.start).chain(self.loads.iter().map(|load| load.after.start));
    let ends = self.loads.iter().map(|load| load.tick).chain(std::iter::once(self.end));

    starts.zip(ends).map(|(start, end)| start..end).collect()
  }

  /// Converts the replay into a loop session that checks each digest on the way and takes each load where it was
  /// taken, as `codec` loads the save the recording kept, building each level it enters with `load` now, as the loop
  /// thread that replays it builds none, with the verdict its check sets at the end. With `recorder`, the replay is
  /// recorded again to its end, and a digest that parts from the recording is expected rather than an error.
  ///
  /// # Errors
  ///
  /// Returns `load`'s error for a level that does not build, an error for commands out of tick order, or an internal
  /// one for a recording from a save whose save no one took (`take_saved`), as the replay would not start from it.
  pub(crate) fn into_session(
    self,
    mut load: impl FnMut(&str) -> XrfResult<GameLevelEntry>,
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
    let mut replay: LoopReplay<GameState> = LoopReplay::from(Self::create_log(self.first.commands, &mut load)?);

    digests.push(self.first.digests);

    for GameRecordedLoad { tick, save, after } in self.loads {
      let log: LoopCommandLog<GameCommand> = Self::create_log(after.commands, &mut load)?;

      replay.then(tick, Self::create_restore(tick, after.start, save, codec), log)?;
      digests.push(after.digests);
    }

    replay.end_at(self.end);

    let check: GameReplayCheck = GameReplayCheck::of_parts(digests, self.end, self.header.fields);
    let verdict: GameReplayVerdictSlot = check.share_verdict();
    let observer: Box<dyn LoopObserver<GameState>> = match recorder {
      // The replay's end, past its last command, so the recording again holds every command replayed.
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

  /// Returns the loop's log of a part's `commands`, building each level one enters with `load`.
  ///
  /// # Errors
  ///
  /// Returns `load`'s error for a level that does not build, or an error for commands out of tick order.
  fn create_log(
    commands: Vec<(u64, GameRecordedCommand)>,
    load: &mut impl FnMut(&str) -> XrfResult<GameLevelEntry>,
  ) -> XrfResult<LoopCommandLog<GameCommand>> {
    let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

    for (tick, command) in commands {
      log.push(tick, GameRecordedLevel::build_command(command, &mut *load)?)?;
    }

    Ok(log)
  }

  /// Returns the load the replay takes at `tick`: `save`, written at tick `to`, loaded as `codec` does. What the load
  /// says of the save, an origin of another build or a part read tolerantly, is logged and refuses nothing: the digests
  /// after it tell whether the replay follows.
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

  /// Returns the recording lines in `file`, each read lazily.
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

  /// Takes the first line as the header and checks that this build can replay it.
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
