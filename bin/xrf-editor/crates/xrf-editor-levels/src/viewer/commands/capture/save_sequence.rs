use std::path::PathBuf;
use std::sync::mpsc::Receiver;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_render::{Renderer, WorldState};
use xrf_level_presentation::LevelAudio;
use xrf_renderer::SequenceEvent;

use crate::render::ShownLevels;
use crate::viewer::LevelViewerDirectory;
use crate::viewer::recording::writer::MediaProbe;
use crate::viewer::sequence::{SequenceCaptureRequest, SequenceOutcome, SequenceSound, SequenceVideo, SequenceWriter};

/// Draw a sequence of consecutive frames in a viewport and write each with its G-buffer flags into a new sequences
/// directory, plus the camera's sound and a video when asked; answers once the last is written.
///
/// A sequence with sound is refused up front when the viewport's level plays none; a sequence that fails once its
/// directory is made removes the directory.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "save_sequence")]
pub(crate) async fn levels_save_sequence(
  renderer: State<'_, Renderer>,
  world: State<'_, WorldState>,
  shown: State<'_, ShownLevels>,
  directories: State<'_, EditorDirectories>,
  execution: State<'_, ExecutionState>,
  request: SequenceCaptureRequest,
) -> TauriResult<SequenceOutcome> {
  let SequenceCaptureRequest {
    viewport,
    sequence,
    name,
    has_sound,
    has_video,
  } = request;

  if has_sound && !world.lock().has_sound(viewport) {
    return Err(String::from(
      "The viewport's level plays no sound, so a sequence has none to record",
    ));
  }

  let sequences: PathBuf = LevelViewerDirectory::Sequences.get_path(&directories)?;
  let renderer: Renderer = renderer.inner().clone();
  let audio: LevelAudio = shown.get_audio().clone();

  execution
    .run_blocking("Saving a sequence", move || -> TauriResult<SequenceOutcome> {
      let directory: PathBuf = LevelViewerDirectory::find_new_sequence(&sequences, &name)?;
      // Refused before anything draws when this system cannot write video.
      let mut video: Option<SequenceVideo> = has_video
        .then(|| SequenceVideo::new(&sequence, &MediaProbe::MEDIA_FOUNDATION, &directory))
        .transpose()?;
      // The sound needs the sequence's first frame, so it starts before the sequence.
      let sound: Option<SequenceSound> = has_sound
        .then(|| {
          SequenceSound::start(
            &sequence,
            &audio.server,
            &audio.sequences,
            video.as_mut().and_then(SequenceVideo::take_sound),
          )
        })
        .transpose()?;
      let mut writer: SequenceWriter = SequenceWriter::new(LevelViewerDirectory::make(directory)?, &sequence);

      if let Some(sound) = sound {
        writer = writer.with_sound(sound);
      }

      if let Some(video) = video {
        writer = writer.with_video(video);
      }

      let events: Receiver<SequenceEvent> = renderer.capture_sequence(viewport, sequence);

      writer.receive(&events)
    })
    .await?
}
