use std::sync::mpsc::Sender;
use std::time::Duration;

use xrf_error::XrfError;
use xrf_renderer_contract::{RenderSceneId, RenderTextureFiltering};

use crate::capture::capture_event::CaptureEvent;
use crate::capture::capture_plan::CapturePlan;
use crate::capture::capture_shot::CaptureShot;
use crate::capture::object::object_shot::ObjectShot;
use crate::frame::level_time::LevelTime;
use crate::frame::readback::frame_capture::FrameCapture;
use crate::pass::view::view_binding::ViewBinding;
use crate::view::scene_view::SceneView;

/// Stage of a capture: metering its exposure, drawing or awaiting an object's framing view, settling a shot, or
/// awaiting the last readbacks.
#[derive(Clone, Copy, Debug, PartialEq)]
enum CaptureStage {
  Metering { frames: u32 },
  Framing,
  Framed,
  Shot { index: usize, frames: u32 },
  Reading,
}

/// Capture of a level map or an object's picture, drawn in a viewport beside its own frames through a separate scene
/// view.
pub(crate) struct CaptureJob {
  plan: CapturePlan,
  /// Captured scene, which the viewport may not show yet.
  scene: RenderSceneId,
  /// Fixed time of what the view and the texture sequences animate.
  held_time: Duration,
  stage: CaptureStage,
  /// Scene view and camera binding, created once a GPU is available.
  view: Option<(SceneView, ViewBinding)>,
  /// Shots being read back, with their index in the plan.
  in_flight: Vec<(usize, FrameCapture)>,
  /// Framing view being read back.
  framed: Option<FrameCapture>,
  events: Sender<CaptureEvent>,
  is_ended: bool,
}

impl CaptureJob {
  /// Clock step of each drawn frame, a sixtieth of a second whatever the real frame time, so metering always settles
  /// alike.
  const FRAME_STEP: Duration = Duration::from_micros(16_667);

  /// Held time of a level map, so its tiles meet in the same waves and it draws alike every time.
  const MAP_TIME: Duration = Duration::ZERO;

  pub(crate) fn new(plan: CapturePlan, scene: RenderSceneId, events: Sender<CaptureEvent>) -> Self {
    let mut job: Self = Self {
      stage: if plan.framing.is_some() {
        CaptureStage::Framing
      } else {
        CaptureStage::Metering { frames: 0 }
      },
      held_time: plan.framing.as_ref().map_or(Self::MAP_TIME, ObjectShot::get_time),
      plan,
      scene,
      view: None,
      in_flight: Vec::new(),
      framed: None,
      events,
      is_ended: false,
    };

    job.send(CaptureEvent::Progress {
      drawn: 0,
      total: job.plan.get_shot_count(),
    });

    job
  }

  /// Returns the shot this frame draws, or `None` while the capture waits for a readback.
  pub(crate) fn get_drawn_shot(&self) -> Option<CaptureShot> {
    match self.stage {
      CaptureStage::Metering { .. } => self.plan.meter,
      CaptureStage::Framing => self.plan.framing.map(CaptureShot::Object),
      CaptureStage::Shot { index, .. } => self.plan.shots.get(index).copied(),
      CaptureStage::Framed | CaptureStage::Reading => None,
    }
  }

  /// Returns whether it captures an object's picture rather than a level.
  pub(crate) fn is_of_object(&self) -> bool {
    self.plan.framing.is_some()
  }

  /// Returns the captured scene.
  pub(crate) fn get_scene(&self) -> RenderSceneId {
    self.scene
  }

  /// Returns the fixed time of what the view and the texture sequences animate.
  pub(crate) fn get_held_time(&self) -> Duration {
    self.held_time
  }

  /// Returns the texture filtering of an object's capture, or `None` for the renderer's own.
  pub(crate) fn get_texture_filtering(&self) -> Option<RenderTextureFiltering> {
    self.plan.texture_filtering
  }

  /// Returns whether this frame meters the exposure rather than drawing a shot.
  pub(crate) fn is_metering(&self) -> bool {
    matches!(self.stage, CaptureStage::Metering { .. })
  }

  /// Returns whether no shot is drawn yet: the exposure is being metered, or the framing view is still to be drawn.
  pub(crate) fn is_starting(&self) -> bool {
    self.is_metering() || self.stage == CaptureStage::Framing
  }

  /// Returns whether this frame is copied out: a shot's last settling frame, or the framing view's first, which needs
  /// no settling.
  pub(crate) fn is_kept_frame(&self) -> bool {
    match self.stage {
      CaptureStage::Framing => true,
      CaptureStage::Shot { frames, .. } => frames + 1 >= self.plan.settle_frames.max(1),
      _ => false,
    }
  }

  /// Returns the scene view and its camera binding, creating them with `make` on the first call.
  ///
  /// The new view's clock advances by a fixed step each frame, and what it animates is held at the capture's time.
  pub(crate) fn get_view_mut(
    &mut self,
    make: impl FnOnce() -> (SceneView, ViewBinding),
  ) -> (&mut SceneView, &ViewBinding) {
    let held_time: Duration = self.held_time;
    let (view, binding): &mut (SceneView, ViewBinding) = self.view.get_or_insert_with(|| {
      let (mut view, binding): (SceneView, ViewBinding) = make();

      view.step_clock(Some(Self::FRAME_STEP));
      view.hold_time(LevelTime::new(held_time));

      (view, binding)
    });

    (view, binding)
  }

  /// Returns the scene view and its camera binding, or `None` before they are created.
  pub(crate) fn get_view(&self) -> Option<(&SceneView, &ViewBinding)> {
    self.view.as_ref().map(|(view, binding)| (view, binding))
  }

  /// Returns the scene view, or `None` before it is created.
  pub(crate) fn get_scene_view_mut(&mut self) -> Option<&mut SceneView> {
    self.view.as_mut().map(|(view, _)| view)
  }

  /// Ends the drawn frame and moves to the next stage, taking the copied shot in `kept`.
  ///
  /// A shot whose copy was not recorded is drawn again.
  pub(crate) fn advance(&mut self, kept: Option<FrameCapture>) {
    if let Some((view, _)) = self.view.as_mut() {
      view.end_frame();
    }

    self.stage = match self.stage {
      CaptureStage::Metering { frames } if frames + 1 >= self.plan.meter_frames => {
        if let Some((view, _)) = self.view.as_mut() {
          view.freeze_exposure(true);
        }

        CaptureStage::Shot { index: 0, frames: 0 }
      }
      CaptureStage::Metering { frames } => CaptureStage::Metering { frames: frames + 1 },
      CaptureStage::Framing => match kept.filter(FrameCapture::is_recorded) {
        Some(capture) => {
          capture.request();
          self.framed = Some(capture);

          CaptureStage::Framed
        }
        None => CaptureStage::Framing,
      },
      CaptureStage::Framed => CaptureStage::Framed,
      CaptureStage::Shot { index, frames } => match kept.filter(FrameCapture::is_recorded) {
        Some(capture) => {
          capture.request();
          self.in_flight.push((index, capture));
          self.send(CaptureEvent::Progress {
            drawn: index as u32 + 1,
            total: self.plan.get_shot_count(),
          });

          if index + 1 < self.plan.shots.len() {
            CaptureStage::Shot {
              index: index + 1,
              frames: 0,
            }
          } else {
            CaptureStage::Reading
          }
        }
        None => CaptureStage::Shot {
          index,
          frames: frames + 1,
        },
      },
      CaptureStage::Reading => CaptureStage::Reading,
    };
  }

  /// Sends the caller each shot read back, and the end once all are, and plans an object's shot once its framing view
  /// is back. Ends the capture when the caller is gone.
  pub(crate) fn poll(&mut self) {
    self.send(CaptureEvent::Running);

    if let Some(framed) = self.framed.take() {
      match framed.take() {
        // Reading here is cheap: the framing view is one small picture.
        Some(framed) => match framed.read().and_then(|framed| self.plan.frame(&framed)) {
          Ok(()) => self.stage = CaptureStage::Shot { index: 0, frames: 0 },
          Err(error) => return self.stop(error),
        },
        None => self.framed = Some(framed),
      }
    }

    for (index, capture) in std::mem::take(&mut self.in_flight) {
      match capture.take() {
        Some(capture) => match self.plan.shots.get(index).copied() {
          Some(shot) => self.send(CaptureEvent::Shot { shot, capture }),
          None => {
            return self.stop(XrfError::internal(format!(
              "A capture read back shot {index} it never planned"
            )));
          }
        },
        None => self.in_flight.push((index, capture)),
      }
    }

    if self.stage == CaptureStage::Reading && self.in_flight.is_empty() && !self.is_ended {
      self.is_ended = true;
      self.send(CaptureEvent::Finished);
    }
  }

  /// Stops the capture and sends the caller `error`; nothing more is drawn or read back.
  pub(crate) fn stop(&mut self, error: XrfError) {
    if !self.is_ended {
      self.is_ended = true;
      self.in_flight.clear();
      self.framed = None;
      let _ = self.events.send(CaptureEvent::Stopped { error });
    }
  }

  /// Returns whether the capture finished or stopped.
  pub(crate) fn is_ended(&self) -> bool {
    self.is_ended
  }

  /// Sends `event` to the caller, ending the capture when the receiver is gone.
  fn send(&mut self, event: CaptureEvent) {
    if self.events.send(event).is_err() {
      self.is_ended = true;
      self.in_flight.clear();
      self.framed = None;
    }
  }
}
