use crate::viewer::recording::RecordingSlot;

/// Recording slot of the level viewer, with the Media Foundation recorder on Windows.
#[cfg(windows)]
pub(crate) type LevelRecordings = RecordingSlot<crate::viewer::recording::ViewportRecorder>;

/// Recording slot of the level viewer, always empty outside Windows.
#[cfg(not(windows))]
pub(crate) type LevelRecordings = RecordingSlot<crate::viewer::recording::NoRecording>;
