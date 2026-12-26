use std::path::PathBuf;

use tauri::State;
use tauri::ipc::Channel;
use xrf_audio::AudioServer;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::window::InvokingWindow;
use xrf_editor_render::{Renderer, WorldState};
use xrf_renderer_contract::{RenderFrameReport, RenderViewportId};

use crate::render::ShownLevels;
use crate::viewer::LevelViewerDirectory;
use crate::viewer::recording::writer::MediaProbe;
use crate::viewer::recording::{LevelRecordings, RecordingProgress};

/// Records a viewport and its camera's sound into a new video of the recordings directory, at the viewport's drawn
/// size, and returns the file.
///
/// Until the recording stops, the recorded camera is heard regardless of window focus. `progress` receives a few
/// updates a second, and the reason when the recording ends by itself. The recording also stops when the calling
/// window's page reloads or the window closes.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "start_recording")]
#[expect(
  clippy::too_many_arguments,
  reason = "Tauri injects each managed state as an argument of its own"
)]
pub(crate) async fn levels_start_recording(
  window: InvokingWindow,
  renderer: State<'_, Renderer>,
  shown: State<'_, ShownLevels>,
  world: State<'_, WorldState>,
  directories: State<'_, EditorDirectories>,
  execution: State<'_, ExecutionState>,
  recordings: State<'_, LevelRecordings>,
  viewport: RenderViewportId,
  name: String,
  progress: Channel<RecordingProgress>,
) -> TauriResult<PathBuf> {
  // Read before anything waits, so the start notices a page that closes from here on.
  let released: u64 = recordings.count_releases(window.get_label());

  // Refused before the frame is requested; the start itself checks again under the slot's lock.
  if recordings.is_recording() {
    return Err(String::from("A recording runs already"));
  }

  MediaProbe::MEDIA_FOUNDATION.load()?;

  let server: AudioServer = shown.get_audio().server.clone();
  let frame: RenderFrameReport = renderer
    .describe_frame(viewport)
    .await?
    .filter(|frame| frame.width > 1 && frame.height > 1)
    .ok_or_else(|| format!("Viewport {} has drawn no frame to record", viewport.0))?;
  let directory: PathBuf = LevelViewerDirectory::Recordings.get_path(&directories)?;
  let renderer: Renderer = renderer.inner().clone();
  let recordings: LevelRecordings = recordings.inner().clone();
  let world: WorldState = world.inner().clone();
  let window: String = window.get_label().to_owned();

  #[cfg(windows)]
  {
    use crate::viewer::recording::ViewportRecorder;

    execution
      .run_blocking("Starting a recording", move || {
        recordings.start(&window, released, &world, viewport, || {
          let file: PathBuf =
            LevelViewerDirectory::find_free_recording(&LevelViewerDirectory::make(directory)?, &name)?;
          let recorder: ViewportRecorder = ViewportRecorder::start(
            &renderer,
            &server,
            viewport,
            window.clone(),
            (frame.width, frame.height),
            file.clone(),
            progress,
          )?;

          Ok((recorder, file))
        })
      })
      .await?
  }

  #[cfg(not(windows))]
  {
    let _ = (
      frame, directory, renderer, recordings, world, execution, server, name, progress, window, released,
    );

    Err(MediaProbe::MEDIA_FOUNDATION.load().err().unwrap_or_default())
  }
}
