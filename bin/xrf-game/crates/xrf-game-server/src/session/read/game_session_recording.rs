use std::path::PathBuf;

use xrf_error::{XrfError, XrfResult};
use xrf_game_state::GameSpawnStart;

use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::record::game_recording_file::GameRecordingFile;
use crate::session::record::game_recording_header::GameRecordingHeader;
use crate::session::record::game_replay::GameReplay;

/// The replay and the recording a load's `GameRecordingRequest` asks for, opened before the level is read: the replay
/// read and checked against the spawn, and the recording's file created, its header written once the state names its
/// fields.
pub(crate) struct GameSessionRecording {
  /// The recording replayed; `None` unless the request replays one.
  pub(crate) replay: Option<GameReplay>,
  /// The file the session records to; `None` unless the request records.
  pub(crate) file: Option<GameRecordingFile>,
}

impl GameSessionRecording {
  /// Opens what `request` asks to replay and record from `spawn`: the replay before the recorder, so one that does not
  /// read leaves no new file.
  ///
  /// # Errors
  ///
  /// Returns an error for a replay asked from a save, a replay that does not read or is of another spawn, or a
  /// recording that cannot be written.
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
