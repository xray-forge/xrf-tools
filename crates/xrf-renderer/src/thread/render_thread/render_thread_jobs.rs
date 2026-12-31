use std::sync::mpsc::Sender;

use xrf_error::{XrfError, XrfResult};
use xrf_renderer_contract::{RenderSceneId, RenderSequenceCapture, RenderViewportId, RenderViewportJob};

use super::RenderThread;
use crate::capture::capture_event::CaptureEvent;
use crate::capture::capture_job::CaptureJob;
use crate::capture::capture_plan::CapturePlan;
use crate::capture::record::record_event::RecordEvent;
use crate::capture::record::record_job::RecordJob;
use crate::capture::sequence::sequence_event::SequenceEvent;
use crate::capture::sequence::sequence_job::SequenceJob;
use crate::viewport::render_viewport::RenderViewport;

impl RenderThread {
  /// Starts recording a viewport at `size` pixels, or tells `events` why it cannot: another long job runs, or the size
  /// is zero or exceeds the GPU's largest texture.
  pub(super) fn begin_record(&mut self, id: RenderViewportId, size: (u32, u32), events: Sender<RecordEvent>) {
    let sides = 1..=self.get_most_texture();
    let is_drawable: bool = sides.contains(&size.0) && sides.contains(&size.1);
    let found: XrfResult = self.find_idle_viewport(id).and_then(|_| {
      is_drawable.then_some(()).ok_or_else(|| {
        XrfError::invalid(format!(
          "A recording is 1 to {} pixels a side, not {}×{}",
          sides.end(),
          size.0,
          size.1
        ))
      })
    });

    match (found, self.viewports.get_mut(&id)) {
      (Ok(()), Some(viewport)) => viewport.start_record(RecordJob::new(size, events)),
      (Err(error), _) => {
        let _ = events.send(RecordEvent::Stopped { error });
      }
      (Ok(()), None) => {}
    }
  }

  /// Starts a viewport's sequence, or tells `events` why it cannot: another long job runs, no level is shown, or the
  /// sequence is invalid.
  pub(super) fn begin_sequence(
    &mut self,
    id: RenderViewportId,
    sequence: RenderSequenceCapture,
    events: Sender<SequenceEvent>,
  ) {
    let job: XrfResult<SequenceJob> = self
      .find_idle_viewport(id)
      .and_then(|viewport| Self::require_level(viewport, "sequence"))
      .and_then(|_| SequenceJob::new(sequence, events.clone()));

    match (job, self.viewports.get_mut(&id)) {
      (Ok(job), Some(viewport)) => viewport.start_sequence(job),
      (Err(error), _) => {
        let _ = events.send(SequenceEvent::Stopped { error });
      }
      (Ok(_), None) => {}
    }
  }

  /// Starts a viewport's capture from `plan`, or tells `events` why it cannot: another long job runs, no scene is shown
  /// or requested, or the plan failed.
  pub(super) fn begin_capture(
    &mut self,
    id: RenderViewportId,
    events: Sender<CaptureEvent>,
    plan: XrfResult<CapturePlan>,
  ) {
    // A capture whose caller is gone ends here rather than with the next frame, so it does not refuse this one.
    for viewport in self.viewports.values_mut() {
      viewport.poll_jobs();
    }

    // A requested scene may be shown only by a later frame, so the capture is of that scene and waits for it.
    let asked: Option<RenderSceneId> = self.get_asked_scene(id);
    let planned: XrfResult<(CapturePlan, RenderSceneId)> = self.find_idle_viewport(id).and_then(|viewport| {
      let scene: RenderSceneId = asked.map_or_else(|| Self::require_level(viewport, "capture"), Ok)?;

      Ok((plan?, scene))
    });

    match (planned, self.viewports.get_mut(&id)) {
      (Ok((plan, scene)), Some(viewport)) => viewport.start_capture(CaptureJob::new(plan, scene, events)),
      (Err(error), _) => {
        let _ = events.send(CaptureEvent::Stopped { error });
      }
      (Ok(_), None) => {}
    }
  }

  /// Returns the GPU's maximum texture size in pixels, or the guaranteed minimum before a GPU is started.
  pub(super) fn get_most_texture(&self) -> u32 {
    self
      .get_context()
      .map_or(wgpu::Limits::default().max_texture_dimension_2d, |context| {
        context.device.limits().max_texture_dimension_2d
      })
  }

  /// Returns a viewport for a long job: a recording, a sequence, or a map or object capture.
  ///
  /// Only one long job runs at a time over all viewports, since a sequence sets every scene's clock and a capture
  /// holds the shared texture sequences. Screenshots are not limited.
  ///
  /// # Errors
  ///
  /// Returns an error when the viewport is gone, or names the job that is already running.
  fn find_idle_viewport(&self, id: RenderViewportId) -> XrfResult<&RenderViewport> {
    let viewport: &RenderViewport = self
      .viewports
      .get(&id)
      .ok_or_else(|| XrfError::invalid(format!("Viewport {} is no longer drawn", id.0)))?;

    for busy in self.viewports.values() {
      let id: u32 = busy.get_id().0;
      let running: String = match busy.get_job() {
        None => continue,
        Some(RenderViewportJob::Recording) => format!("Viewport {id} is being recorded"),
        Some(RenderViewportJob::Sequence) => format!("Viewport {id} draws a sequence"),
        Some(RenderViewportJob::Capture) => format!("Viewport {id} captures a level map or an object"),
      };

      return Err(XrfError::invalid(running));
    }

    Ok(viewport)
  }

  /// Returns the level `viewport` shows.
  ///
  /// # Errors
  ///
  /// Returns an error naming the intended `work` when the viewport shows no level.
  fn require_level(viewport: &RenderViewport, work: &str) -> XrfResult<RenderSceneId> {
    viewport
      .get_shown_scene()
      .ok_or_else(|| XrfError::invalid(format!("Viewport {} shows no level to {work}", viewport.get_id().0)))
  }
}
