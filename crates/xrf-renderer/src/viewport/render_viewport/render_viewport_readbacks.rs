use xrf_collections::HashMap;
use xrf_error::XrfError;
use xrf_math::glam::{Mat4, Vec3};

use super::RenderViewport;
use crate::contract::viewport::render_level_hit::RenderLevelHit;
use crate::contract::viewport::render_pick::RenderPick;
use crate::frame::readback::frame_capture::{CaptureReply, FrameCapture};
use crate::host::world::render_scene_id::RenderSceneId;
use crate::scene::level::level_scene::LevelScene;
use crate::viewport::capture::capture_in_flight::CaptureInFlight;
use crate::viewport::capture::pending_screenshot::PendingScreenshot;
use crate::viewport::pick::drawn_pick::DrawnPick;
use crate::viewport::pick::pending_pick::PendingPick;
use crate::viewport::pick::pick_in_flight::PickInFlight;
use crate::viewport::pick::pick_unprojection::PickUnprojection;

impl RenderViewport {
  /// Frames drawn, which a pick's or capture's answer names its own by.
  pub(crate) fn get_frame(&self) -> u64 {
    self.frame
  }

  /// Asks for a capture of its next presented frame.
  pub(crate) fn ask_capture(&mut self, reply: CaptureReply) {
    self.captures.push(reply);
  }

  /// Takes the first capture asked for, for this frame.
  pub(crate) fn take_capture(&mut self) -> Option<CaptureReply> {
    (!self.captures.is_empty()).then(|| self.captures.remove(0))
  }

  /// Puts a capture taken for a frame that could not copy it back first, for its next presented frame.
  pub(crate) fn return_capture(&mut self, reply: CaptureReply) {
    self.captures.insert(0, reply);
  }

  /// Asks for a screenshot drawn from its next frame.
  pub(crate) fn ask_screenshot(&mut self, screenshot: PendingScreenshot) {
    self.screenshots.push(screenshot);
  }

  /// Takes the first screenshot asked for, for this frame.
  pub(crate) fn take_screenshot(&mut self) -> Option<PendingScreenshot> {
    (!self.screenshots.is_empty()).then(|| self.screenshots.remove(0))
  }

  /// Keeps a capture or screenshot copied out of this frame until it is back.
  pub(crate) fn await_capture(&mut self, capture: FrameCapture, reply: CaptureReply) {
    self.captures_in_flight.push(CaptureInFlight { capture, reply });
  }

  /// Asks for a pick of its next drawn frame; one asked while it shows no scene meets nothing at once.
  pub(crate) fn ask_pick(&mut self, pick: PendingPick) {
    if self.shown.is_some() {
      self.picks.push(pick);
    } else {
      pick.miss(self.frame);
    }
  }

  /// Takes the first pick asked for, for this frame to draw.
  pub(crate) fn take_pick(&mut self) -> Option<PendingPick> {
    (!self.picks.is_empty()).then(|| self.picks.remove(0))
  }

  /// Puts a pick taken for a frame that did not draw it back first, for the next frame.
  pub(crate) fn return_pick(&mut self, pick: PendingPick) {
    self.picks.insert(0, pick);
  }

  /// Keeps a pick this frame drew into the readback `slot` until it is back.
  pub(crate) fn await_pick(&mut self, slot: usize, DrawnPick { pick, unprojection }: DrawnPick) {
    self.picks_in_flight.push(PickInFlight {
      pick,
      slot,
      unprojection,
      frame: self.frame,
    });
  }

  /// Answers the picks waiting to be drawn as meeting nothing, for a frame in which it was not drawn.
  pub(crate) fn answer_picks_unseen(&mut self) {
    for pick in std::mem::take(&mut self.picks) {
      pick.miss(self.frame);
    }
  }

  /// Answers the picks and captures whose readbacks a poll found back, keeping those still on their way, and moves on
  /// the long job it runs; a pick names what it hit in the scene it shows, among `scenes`.
  pub(crate) fn answer_readbacks(&mut self, scenes: &HashMap<RenderSceneId, LevelScene>) {
    self.answer_picks(scenes);
    self.answer_captures();
    self.poll_jobs();
  }

  /// Answers every capture in flight as its GPU goes: what was read back, or a refusal where nothing came back, as on a
  /// lost device, whose readbacks may never finish.
  pub(crate) fn release_captures(&mut self) {
    self.stop_capture("The GPU went before the capture was read back");
    self.stop_sequence("The GPU went before the sequence was read back");
    self.stop_record("The GPU went while the viewport was recorded");

    for CaptureInFlight { capture, reply } in std::mem::take(&mut self.captures_in_flight) {
      let _ = reply.send(
        capture
          .take()
          .unwrap_or_else(|| Err(XrfError::internal("The GPU went before the capture was read back"))),
      );
    }
  }

  fn answer_picks(&mut self, scenes: &HashMap<RenderSceneId, LevelScene>) {
    let in_flight: Vec<PickInFlight> = std::mem::take(&mut self.picks_in_flight);

    for entry in in_flight {
      let Some((scene, level)) = self
        .shown
        .as_ref()
        .and_then(|shown| Some((scenes.get(&shown.scene)?, &shown.view)))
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
        Some(result) => {
          let _ = entry.reply.send(result);
        }
        None => self.captures_in_flight.push(entry),
      }
    }
  }
}
