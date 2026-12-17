use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_renderer_contract::RenderViewportId;

use super::RenderThread;
use crate::capture::capture_job::CaptureJob;
use crate::capture::record::record_shot::RecordShot;
use crate::capture::sequence::sequence_job::SequenceJob;
use crate::capture::sequence::sequence_shot::SequenceShot;
use crate::frame::readback::frame_capture::FrameCapture;
use crate::thread::copies::capture_copy::CaptureCopy;
use crate::thread::copies::capture_retry::CaptureRetry;
use crate::thread::copies::record_copy::RecordCopy;
use crate::thread::copies::sequence_copy::SequenceCopy;
use crate::thread::copies::shot_copy::ShotCopy;
use crate::thread::views::readied_view::ReadiedView;
use crate::view::scene_view::SceneView;
use crate::view::view_id::ViewId;
use crate::viewport::capture::pending_screenshot::PendingScreenshot;
use crate::window::display_target::DisplayTarget;
use crate::window::window_frame::WindowFrame;
use crate::window::window_viewport::WindowViewport;

impl RenderThread {
  /// The captures this frame copies out of their window's image once it is composed, before it is presented, and the
  /// screenshots it draws apart, each read once back. A viewport gives one of each a frame, the first asked, so those
  /// asked together land on consecutive frames.
  pub(super) fn take_captures(&mut self, device: &wgpu::Device, windows: &[WindowFrame]) -> Vec<CaptureCopy> {
    let mut captures: Vec<CaptureCopy> = Vec::new();

    for window in windows {
      for WindowViewport { id, rect, shown } in &window.drawn {
        // What a viewport drawing no picture of its own was asked waits for the frame that does.
        let Some(viewport) = self
          .viewports
          .get_mut(id)
          .filter(|viewport| viewport.is_drawing_own_picture())
        else {
          continue;
        };

        if let Some(reply) = viewport.take_capture() {
          // Refused here for a swapchain the platform cannot copy from, rather than failing every window's frame.
          let capture: XrfResult<FrameCapture> = if window.is_copyable {
            FrameCapture::new(device, window.target.format, *shown, viewport.get_frame())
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
            device,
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

  /// The captures' shots this frame copies out, each on the last of its settling frames, of those readied this frame
  /// (`frames`), drawn into the captures' own target; a shot that cannot be copied stops its capture.
  pub(super) fn take_capture_shots(&mut self, device: &wgpu::Device, frames: &[ReadiedView]) -> Vec<ShotCopy> {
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

      // A capture's shot is copied out as a screenshot is, a map's tile with its depth's coverage.
      match FrameCapture::new_screenshot(
        device,
        DisplayTarget::CAPTURE.format,
        shot.get_drawn_size(),
        viewport.get_frame(),
      ) {
        Ok(capture) => shots.push(ShotCopy {
          viewport: id.get_viewport(),
          capture: match shot.is_covered() {
            true => capture.with_coverage(device),
            false => capture,
          },
        }),
        Err(error) => viewport.stop_capture(&error.to_string()),
      }
    }

    shots
  }

  /// The sequences' frames this frame copies out, each one read back drawn by a viewport readied this frame (`frames`),
  /// in the captures' own target at the viewport's whole size; a frame that cannot be copied stops its sequence.
  pub(super) fn take_sequence_shots(
    &mut self,
    device: &wgpu::Device,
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
          device,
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

  /// The recording frames to copy out: for each viewport prepared this frame (`frames`) at least a sixtieth of a second
  /// after its last at `now`.
  pub(super) fn take_record_shots(
    &mut self,
    device: &wgpu::Device,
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
          .take_shot(device, now)?;

        Some(RecordCopy { viewport, shot })
      })
      .collect()
  }

  /// Puts captures a window gave no image for back at the front of their viewport's, for its next presented frame;
  /// answers one whose viewport is gone.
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
