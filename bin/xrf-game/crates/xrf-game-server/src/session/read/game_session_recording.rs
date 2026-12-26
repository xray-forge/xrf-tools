use std::path::PathBuf;

use xrf_error::{XrfError, XrfResult};
use xrf_game_state::GameSpawnStart;

use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::record::game_recording_file::GameRecordingFile;
use crate::session::record::game_recording_header::GameRecordingHeader;
use crate::session::record::game_replay::GameReplay;

/// Replay and recording a load requests, opened before the level is read. The recording's header is written later, once
/// the state names its fields.
pub(crate) struct GameSessionRecording {
  /// Recording to replay; `None` unless the request replays one.
  pub(crate) replay: Option<GameReplay>,
  /// File the session records to; `None` unless the request records.
  pub(crate) file: Option<GameRecordingFile>,
}

impl GameSessionRecording {
  /// Opens the replay and the recording of `request`. The replay reads first, so one that fails leaves no new file.
  ///
  /// # Errors
  ///
  /// Returns an error for a replay from a save, a replay that does not read or is of another spawn, or a recording that
  /// cannot be written.
  pub(crate) fn open(request: &GameLoadRequest, spawn: &GameSpawnStart) -> XrfResult<Self> {
    if let (GameLoadSource::Saved { .. }, Some(GameRecordingRequest::Replay { .. })) =
      (&request.game, &request.recording)
    {
      return Err(XrfError::unsupported(
        "a replay starts as its recording did, not from a save",
      ));
    }

    let (replay, record): (Option<GameReplay>, Option<&PathBuf>) = match &request.recording {
      Some(GameRecordingRequest::Record(file)) => (None, Some(file)),
      Some(GameRecordingRequest::Replay { file, record, .. }) => (Some(GameReplay::read(file)?), record.as_ref()),
      None => (None, None),
    };

    if let Some(replay) = &replay {
      replay.get_header().check_spawn(spawn.spawn.guid)?;
    }

    let file: Option<GameRecordingFile> = record
      .map(|file| {
        GameRecordingFile::create(
          file,
          &GameRecordingHeader::of(request, request.game.get_seed(), spawn.spawn.guid),
        )
      })
      .transpose()?;

    Ok(Self { replay, file })
  }
}
