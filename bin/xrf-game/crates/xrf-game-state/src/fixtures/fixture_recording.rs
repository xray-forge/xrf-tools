//! The recorder and save codec of a test session, which only this crate's own tests drive.

use std::path::Path;
use std::sync::Arc;

use crate::fixtures::fixture_states::{save_context, walking_state};
use crate::record::game_recorder::GameRecorder;
use crate::record::game_recording_file::GameRecordingFile;
use crate::record::game_recording_header::GameRecordingHeader;
use crate::save::game_save_codec::GameSaveCodec;

/// Creates the codec a walking state's session saves with, as a recorder keeps its loads.
pub(crate) fn save_codec() -> GameSaveCodec {
  GameSaveCodec {
    context: Arc::new(save_context(&walking_state().static_data)),
  }
}

/// Creates a recorder of the walk to `file`, starting as `header` says and naming the fields every state names, keeping
/// its loads as a walking state saves.
pub(crate) fn recorder(file: &Path, header: &GameRecordingHeader) -> GameRecorder {
  GameRecorder::open(
    GameRecordingFile::create(file, header).expect("the recording starts"),
    save_codec(),
    &walking_state(),
  )
  .expect("the recording's header is written")
}
