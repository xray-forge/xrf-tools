use std::path::PathBuf;

use xrf_error::{XrfError, XrfResult};
use xrf_game_graph::WorldGraph;

use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::game_session_request::GameSessionRequest;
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
  /// Opens the replay and the recording of `request` in the world of `graph`. The replay reads first, so one that fails
  /// leaves no new file.
  ///
  /// # Errors
  ///
  /// Returns an error for a replay from a save, a replay that does not read or is of another world, or a recording that
  /// cannot be written.
  pub(crate) fn open(request: &GameSessionRequest, graph: &WorldGraph) -> XrfResult<Self> {
    if let (Some(_), Some(GameRecordingRequest::Replay { .. })) = (&request.saved, &request.recording) {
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
      replay.get_header().check_world(graph)?;
    }

    let file: Option<GameRecordingFile> = record
      .map(|file| GameRecordingFile::create(file, &GameRecordingHeader::of(request, graph)))
      .transpose()?;

    Ok(Self { replay, file })
  }
}
