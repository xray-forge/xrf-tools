use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_renderer_contract::RenderViewportId;

use super::RenderThread;
use crate::capture::capture_job::CaptureJob;
use crate::capture::record::record_shot::RecordShot;
use crate::capture::sequence::sequence_job::SequenceJob;
use crate::capture::sequence::sequence_shot::SequenceShot;
use crate::frame::readback::frame_capture::FrameCapture;
use crate::frame::readback::pool::readback_pool::ReadbackPool;
use crate::frame::view_id::ViewId;
use crate::thread::copies::capture_copy::CaptureCopy;
use crate::thread::copies::capture_retry::CaptureRetry;
use crate::thread::copies::record_copy::RecordCopy;
use crate::thread::copies::sequence_copy::SequenceCopy;
use crate::thread::copies::shot_copy::ShotCopy;
use crate::thread::views::readied_view::ReadiedView;
use crate::view::scene_view::SceneView;
use crate::viewport::capture::pending_screenshot::PendingScreenshot;
use crate::window::display_target::DisplayTarget;
use crate::window::window_frame::WindowFrame;
use crate::window::window_viewport::WindowViewport;

impl RenderThread {
  /// Takes the captures to copy out of the windows' composed images and the screenshots to draw apart this frame.
  ///
  /// Each viewport gives at most one of each per frame, the oldest first, so requests made together land on consecutive
  /// frames.
  pub(super) fn take_captures(&mut self, readbacks: &ReadbackPool, windows: &[WindowFrame]) -> Vec<CaptureCopy> {
    let mut captures: Vec<CaptureCopy> = Vec::new();

    for window in windows {
      for WindowViewport { id, rect, shown } in &window.drawn {
        // A request to a viewport that draws no picture of its own waits for a frame that does.
        let Some(viewport) = self
          .viewports
          .get_mut(id)
          .filter(|viewport| viewport.is_drawing_own_picture())
        else {
          continue;
        };

        if let Some(reply) = viewport.take_capture() {
          // Refused here when the swapchain cannot be copied from, since a failed copy would fail every window's frame.
          let capture: XrfResult<FrameCapture> = if window.is_copyable {
            FrameCapture::new(readbacks, window.target.format, *shown, viewport.get_frame())
          } else {
            Err(XrfError::unsupported(
              "Capturing a window whose swapchain the platform allows no copy out of",
            ))
          };

          match capture {
            Ok(capture) => captures.push(CaptureCopy {
              viewport: *id,
              capture,
              reply,
            }),
            Err(error) => {
              let _ = reply.send(Err(error));
            }
          }
        }

        if let Some(PendingScreenshot { screenshot, reply }) = viewport.take_screenshot() {
          match FrameCapture::new_screenshot(
            readbacks,
            DisplayTarget::CAPTURE.format,
            (rect.width, rect.height),
            viewport.get_frame(),
          ) {
            Ok(capture) => captures.push(CaptureCopy {
              viewport: *id,
              capture: capture.with_screenshot(screenshot),
              reply,
            }),
            Err(error) => {
              let _ = reply.send(Err(error));
            }
          }
        }
      }
    }

    captures
  }

  /// Takes the capture shots to copy out this frame, among the views in `frames`.
  ///
  /// Each is drawn into its own target and copied on its last settling frame; a shot that cannot be copied stops its
  /// capture.
  pub(super) fn take_capture_shots(&mut self, readbacks: &ReadbackPool, frames: &[ReadiedView]) -> Vec<ShotCopy> {
    let mut shots: Vec<ShotCopy> = Vec::new();

    for id in frames.iter().map(|frame| frame.id).filter(|id| id.is_capture()) {
      let Some(viewport) = self.viewports.get_mut(&id.get_viewport()) else {
        continue;
      };
      let Some(shot) = viewport
        .get_capture()
        .filter(|capture| capture.is_kept_frame())
        .and_then(CaptureJob::get_drawn_shot)
      else {
        continue;
      };

      // A shot is copied like a screenshot, with its depth's coverage.
      match FrameCapture::new_screenshot(
        readbacks,
        DisplayTarget::CAPTURE.format,
        shot.get_drawn_size(),
        viewport.get_frame(),
      ) {
        Ok(capture) => shots.push(ShotCopy {
          viewport: id.get_viewport(),
          capture: capture.with_coverage(readbacks),
        }),
        Err(error) => viewport.stop_capture(&error.to_string()),
      }
    }

    shots
  }

  /// Takes the sequence frames to copy out this frame, for viewports whose own view is in `frames`.
  ///
  /// Each is drawn into its own target at the viewport's full size; a frame that cannot be copied stops its sequence.
  pub(super) fn take_sequence_shots(
    &mut self,
    readbacks: &ReadbackPool,
    windows: &[WindowFrame],
    frames: &[ReadiedView],
  ) -> Vec<SequenceCopy> {
    let mut shots: Vec<SequenceCopy> = Vec::new();

    for window in windows {
      for WindowViewport { id, rect, .. } in &window.drawn {
        let Some(viewport) = self
          .viewports
          .get_mut(id)
          .filter(|_| frames.iter().any(|frame| frame.id == ViewId::Own(*id)))
        else {
          continue;
        };
        let (Some(frame), Some(material)) = (
          viewport
            .get_sequence()
            .filter(|sequence| sequence.is_drawing())
            .and_then(SequenceJob::get_kept_frame),
          viewport.get_shown_view().and_then(SceneView::get_render_size),
        ) else {
          continue;
        };

        match SequenceShot::new(
          readbacks,
          DisplayTarget::CAPTURE.format,
          (rect.width, rect.height),
          viewport.get_frame(),
          material,
          frame,
        ) {
          Ok(shot) => shots.push(SequenceCopy { viewport: *id, shot }),
          Err(error) => viewport.stop_sequence(&error.to_string()),
        }
      }
    }

    shots
  }

  /// Takes the recording frames due at `now`, at most one every sixtieth of a second per viewport in `frames`.
  pub(super) fn take_record_shots(
    &mut self,
    readbacks: &ReadbackPool,
    frames: &[ReadiedView],
    now: Instant,
  ) -> Vec<RecordCopy> {
    xrf_profiler::scope!("record frames");

    frames
      .iter()
      .filter(|frame| !frame.id.is_capture())
      .filter_map(|frame| {
        let viewport: RenderViewportId = frame.id.get_viewport();
        let shot: RecordShot = self
          .viewports
          .get_mut(&viewport)?
          .get_record_mut()?
          .take_shot(readbacks, now)?;

        Some(RecordCopy { viewport, shot })
      })
      .collect()
  }

  /// Returns captures whose window gave no image to the front of their viewports' queues, and refuses those whose
  /// viewport is gone.
  pub(super) fn retry_captures(&mut self, retried: Vec<CaptureRetry>) {
    for CaptureRetry { viewport: id, reply } in retried.into_iter().rev() {
      match self.viewports.get_mut(&id) {
        Some(viewport) => viewport.return_capture(reply),
        None => {
          let _ = reply.send(Err(XrfError::invalid(format!("Viewport {} is no longer drawn", id.0))));
        }
      }
    }
  }
}
