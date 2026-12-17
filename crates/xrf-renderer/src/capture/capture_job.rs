use std::sync::mpsc::Sender;
use std::time::Duration;

use xrf_error::XrfError;
use xrf_renderer_contract::{RenderSceneId, RenderTextureFiltering};

use crate::capture::capture_event::CaptureEvent;
use crate::capture::capture_plan::CapturePlan;
use crate::capture::capture_shot::CaptureShot;
use crate::capture::object::object_shot::ObjectShot;
use crate::frame::readback::frame_capture::FrameCapture;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::level_time::LevelTime;
use crate::view::scene_view::SceneView;

/// Where a capture stands: metering its exposure, or drawing the view its shot is framed by and waiting for it back; then
/// settling a shot, or waiting for the last shots back.
#[derive(Clone, Copy, Debug, PartialEq)]
enum CaptureStage {
  Metering { frames: u32 },
  Framing,
  Framed,
  Shot { index: usize, frames: u32 },
  Reading,
}

/// A level map or an object's picture captured in a viewport beside its own frames, through a view of the scene of its
/// own.
pub(crate) struct CaptureJob {
  plan: CapturePlan,
  /// The scene it was asked of, which its viewport may have yet to show.
  scene: RenderSceneId,
  /// The time all that is animated stands still at while it draws, an object's; none for the level's clock.
  held_time: Option<Duration>,
  stage: CaptureStage,
  /// Its view of the scene and its camera on the GPU, made once a GPU is there.
  view: Option<(SceneView, ViewBinding)>,
  /// The shots copied out and on their way back, by their place in the plan.
  in_flight: Vec<(usize, FrameCapture)>,
  /// The framing view copied out and on its way back.
  framed: Option<FrameCapture>,
  events: Sender<CaptureEvent>,
  is_ended: bool,
}

impl CaptureJob {
  /// The time its view's frames are drawn apart: a frame at sixty a second, however long each took, so its metering
  /// settles alike however fast it draws.
  const FRAME_STEP: Duration = Duration::from_micros(16_667);

  pub(crate) fn new(plan: CapturePlan, scene: RenderSceneId, events: Sender<CaptureEvent>) -> Self {
    let mut job: Self = Self {
      stage: if plan.framing.is_some() {
        CaptureStage::Framing
      } else {
        CaptureStage::Metering { frames: 0 }
      },
      held_time: plan.framing.as_ref().map(ObjectShot::get_time),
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

  /// The shot this frame draws: a metering or framing view, a shot settling, or none while those before it come
  /// back.
  pub(crate) fn get_drawn_shot(&self) -> Option<CaptureShot> {
    match self.stage {
      CaptureStage::Metering { .. } => self.plan.meter,
      CaptureStage::Framing => self.plan.framing.map(CaptureShot::Object),
      CaptureStage::Shot { index, .. } => self.plan.shots.get(index).copied(),
      CaptureStage::Framed | CaptureStage::Reading => None,
    }
  }

  /// The scene it was asked of.
  pub(crate) fn get_scene(&self) -> RenderSceneId {
    self.scene
  }

  /// The time all that is animated stands still at while it draws, none for the level's clock.
  pub(crate) fn get_held_time(&self) -> Option<Duration> {
    self.held_time
  }

  /// How its view samples its textures, an object's; `None` where the renderer says.
  pub(crate) fn get_texture_filtering(&self) -> Option<RenderTextureFiltering> {
    self.plan.texture_filtering
  }

  /// Whether this frame meters the exposure rather than drawing a shot.
  pub(crate) fn is_metering(&self) -> bool {
    matches!(self.stage, CaptureStage::Metering { .. })
  }

  /// Whether it has yet to draw the view its shot is framed by.
  pub(crate) fn is_framing(&self) -> bool {
    self.stage == CaptureStage::Framing
  }

  /// Whether this frame's shot is the one copied out: the last of its settling frames, or a framing view's first, which
  /// shows where the object stands before anything settles.
  pub(crate) fn is_kept_frame(&self) -> bool {
    match self.stage {
      CaptureStage::Framing => true,
      CaptureStage::Shot { frames, .. } => frames + 1 >= self.plan.settle_frames.max(1),
      _ => false,
    }
  }

  /// Its view and its camera's binding, made with `make` the first time, its clock stepped by its frames and an
  /// object's animations held at their moment.
  pub(crate) fn get_view_mut(
    &mut self,
    make: impl FnOnce() -> (SceneView, ViewBinding),
  ) -> (&mut SceneView, &ViewBinding) {
    let held_time: Option<Duration> = self.held_time;
    let (view, binding): &mut (SceneView, ViewBinding) = self.view.get_or_insert_with(|| {
      let (mut view, binding): (SceneView, ViewBinding) = make();

      view.step_clock(Some(Self::FRAME_STEP));

      if let Some(time) = held_time {
        view.hold_time(LevelTime::new(time));
      }

      (view, binding)
    });

    (view, binding)
  }

  /// Its view and its camera's binding, none before they are made.
  pub(crate) fn get_view(&self) -> Option<(&SceneView, &ViewBinding)> {
    self.view.as_ref().map(|(view, binding)| (view, binding))
  }

  /// Its view, none before it is made.
  pub(crate) fn get_scene_view_mut(&mut self) -> Option<&mut SceneView> {
    self.view.as_mut().map(|(view, _)| view)
  }

  /// Ends the frame its view drew and moves on, with `kept` the shot copied out of it; a shot whose copy was not
  /// recorded is drawn again.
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

  /// Tells the caller of the shots come back since, and of its end once every shot is back; plans the shot its framing
  /// view is for once that one is.
  pub(crate) fn poll(&mut self) {
    if let Some(framed) = self.framed.take() {
      match framed.take() {
        // Read here, the one small view the next frame's shot is planned from.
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

  /// Stops it, telling the caller why; nothing more is drawn or read back.
  pub(crate) fn stop(&mut self, error: XrfError) {
    if !self.is_ended {
      self.is_ended = true;
      self.in_flight.clear();
      self.framed = None;
      let _ = self.events.send(CaptureEvent::Stopped { error });
    }
  }

  /// Whether it finished or stopped, and draws nothing more.
  pub(crate) fn is_ended(&self) -> bool {
    self.is_ended
  }

  /// Tells the caller; a caller gone ends it, as nothing would hear what it draws.
  fn send(&mut self, event: CaptureEvent) {
    if self.events.send(event).is_err() {
      self.is_ended = true;
      self.in_flight.clear();
      self.framed = None;
    }
  }
}
