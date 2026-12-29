use xrf_collections::HashMap;
use xrf_error::XrfError;
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{RenderLevelHit, RenderPick, RenderSceneId};

use super::RenderViewport;
use crate::frame::readback::frame_capture::{CaptureReply, FrameCapture};
use crate::view::render_scene::RenderScene;
use crate::viewport::capture::capture_in_flight::CaptureInFlight;
use crate::viewport::capture::pending_screenshot::PendingScreenshot;
use crate::viewport::pick::drawn_pick::DrawnPick;
use crate::viewport::pick::pending_pick::PendingPick;
use crate::viewport::pick::pick_in_flight::PickInFlight;
use crate::viewport::pick::pick_unprojection::PickUnprojection;

impl RenderViewport {
  /// Returns the number of frames drawn, which identifies the frame of a pick or capture in its reply.
  pub(crate) fn get_frame(&self) -> u64 {
    self.frame
  }

  /// Queues a capture of the next presented frame.
  pub(crate) fn ask_capture(&mut self, reply: CaptureReply) {
    self.captures.push(reply);
  }

  /// Takes the oldest waiting capture for this frame.
  pub(crate) fn take_capture(&mut self) -> Option<CaptureReply> {
    (!self.captures.is_empty()).then(|| self.captures.remove(0))
  }

  /// Returns a capture its frame could not copy to the front of the queue.
  pub(crate) fn return_capture(&mut self, reply: CaptureReply) {
    self.captures.insert(0, reply);
  }

  /// Queues a screenshot of the next frame.
  pub(crate) fn ask_screenshot(&mut self, screenshot: PendingScreenshot) {
    self.screenshots.push(screenshot);
  }

  /// Takes the oldest waiting screenshot for this frame.
  pub(crate) fn take_screenshot(&mut self) -> Option<PendingScreenshot> {
    (!self.screenshots.is_empty()).then(|| self.screenshots.remove(0))
  }

  /// Keeps a capture or screenshot copied from this frame until it is read back.
  pub(crate) fn await_capture(&mut self, capture: FrameCapture, reply: CaptureReply) {
    self.captures_in_flight.push(CaptureInFlight { capture, reply });
  }

  /// Queues a pick for the next drawn frame, or replies at once that it hit nothing when no scene is shown.
  pub(crate) fn ask_pick(&mut self, pick: PendingPick) {
    if self.shown.is_some() {
      self.picks.push(pick);
    } else {
      pick.miss(self.frame);
    }
  }

  /// Takes the oldest waiting pick for this frame.
  pub(crate) fn take_pick(&mut self) -> Option<PendingPick> {
    (!self.picks.is_empty()).then(|| self.picks.remove(0))
  }

  /// Returns a pick its frame did not draw to the front of the queue.
  pub(crate) fn return_pick(&mut self, pick: PendingPick) {
    self.picks.insert(0, pick);
  }

  /// Keeps a pick drawn into readback `slot` until it is read back.
  pub(crate) fn await_pick(&mut self, slot: usize, DrawnPick { pick, unprojection }: DrawnPick) {
    self.picks_in_flight.push(PickInFlight {
      pick,
      slot,
      unprojection,
      frame: self.frame,
    });
  }

  /// Replies to all waiting picks that they hit nothing, for a frame in which the viewport was not drawn.
  pub(crate) fn answer_picks_unseen(&mut self) {
    for pick in std::mem::take(&mut self.picks) {
      pick.miss(self.frame);
    }
  }

  /// Replies to the picks and captures whose readbacks completed, and advances the running long job.
  ///
  /// A pick is resolved in the scene shown, looked up in `scenes`.
  pub(crate) fn answer_readbacks(&mut self, scenes: &HashMap<RenderSceneId, RenderScene>) {
    self.answer_picks(scenes);
    self.answer_captures();
    self.poll_jobs();
  }

  /// Replies to every capture in flight before the GPU is released, with its result or an error, and stops the long
  /// jobs.
  ///
  /// It does not wait, since readbacks of a lost device may never finish.
  pub(crate) fn release_captures(&mut self) {
    self.stop_capture("The GPU went before the capture was read back");
    self.stop_sequence("The GPU went before the sequence was read back");
    self.stop_record("The GPU went while the viewport was recorded");

    for CaptureInFlight { capture, reply } in std::mem::take(&mut self.captures_in_flight) {
      let _ = reply.send(
        capture
          .take()
          .ok_or_else(|| XrfError::internal("The GPU went before the capture was read back")),
      );
    }
  }

  fn answer_picks(&mut self, scenes: &HashMap<RenderSceneId, RenderScene>) {
    let in_flight: Vec<PickInFlight> = std::mem::take(&mut self.picks_in_flight);

    for entry in in_flight {
      let Some((scene, level)) = self
        .shown
        .as_ref()
        .and_then(|shown| Some((&scenes.get(&shown.scene)?.level, &shown.view)))
      else {
        entry.pick.miss(entry.frame);

        continue;
      };

      match level.take_pick(entry.slot) {
        Some(Ok(texel)) => {
          let PickUnprojection { view, ndc } = entry.unprojection;
          let inverse: Mat4 = view.get_view_projection().inverse();
          let hit: Option<RenderLevelHit> = level.resolve_pick(scene, texel, |stored: f32| -> (Vec3, f32) {
            let point: Vec3 = inverse.project_point3(ndc.extend(stored));

            (point, -view.view.transform_point3(point).z)
          });

          let _ = entry.pick.reply.send(Ok(RenderPick {
            frame: entry.frame,
            hit,
          }));
        }
        Some(Err(error)) => {
          let _ = entry.pick.reply.send(Err(error));
        }
        None => self.picks_in_flight.push(entry),
      }
    }
  }

  fn answer_captures(&mut self) {
    let captures: Vec<CaptureInFlight> = std::mem::take(&mut self.captures_in_flight);

    for entry in captures {
      match entry.capture.take() {
        Some(copy) => {
          let _ = entry.reply.send(Ok(copy));
        }
        None => self.captures_in_flight.push(entry),
      }
    }
  }
}
