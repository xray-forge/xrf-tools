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
  /// Starts recording a viewport at `size` pixels, or tells `events` why not: no long job starts in it, or the size is
  /// zero or past the GPU's largest texture.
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

  /// Starts a viewport's sequence, or tells `events` why not: no long job starts in it, it shows no level, or the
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

  /// Starts a viewport's capture as `plan` plans it, or tells `events` why not: no long job starts in it, it neither
  /// shows a level nor asks for one, or the plan fails.
  pub(super) fn begin_capture(
    &mut self,
    id: RenderViewportId,
    events: Sender<CaptureEvent>,
    plan: impl FnOnce(&RenderViewport) -> XrfResult<CapturePlan>,
  ) {
    // One asked for is shown by a later frame, a model swapped once it can be drawn whole: the capture is of that one,
    // not the one before, and waits for it.
    let asked: Option<RenderSceneId> = self.get_asked_scene(id);
    let planned: XrfResult<(CapturePlan, RenderSceneId)> = self.find_idle_viewport(id).and_then(|viewport| {
      let scene: RenderSceneId = asked.map_or_else(|| Self::require_level(viewport, "capture"), Ok)?;

      Ok((plan(viewport)?, scene))
    });

    match (planned, self.viewports.get_mut(&id)) {
      (Ok((plan, scene)), Some(viewport)) => viewport.start_capture(CaptureJob::new(plan, scene, events)),
      (Err(error), _) => {
        let _ = events.send(CaptureEvent::Stopped { error });
      }
      (Ok(_), None) => {}
    }
  }

  /// The pixels on a side of the GPU's largest texture, or what every GPU draws before one is there.
  pub(super) fn get_most_texture(&self) -> u32 {
    self
      .get_context()
      .map_or(wgpu::Limits::default().max_texture_dimension_2d, |context| {
        context.device.limits().max_texture_dimension_2d
      })
  }

  /// The viewport `id`, for a long job (recording, sequence, map, cubemap or object capture) to start in.
  ///
  /// One long job runs at a time over all viewports: a sequence paces every scene's clock, and an object's capture
  /// holds the texture sequences every scene shares. Screenshots run beside any.
  ///
  /// # Errors
  ///
  /// Returns an error where the viewport is gone or any runs such a job, naming it.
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
        Some(RenderViewportJob::Capture) => format!("Viewport {id} captures a level map, a cubemap or an object"),
      };

      return Err(XrfError::invalid(running));
    }

    Ok(viewport)
  }

  /// The level `viewport` shows.
  ///
  /// # Errors
  ///
  /// Returns an error where it shows none, naming what it was asked to do with it (`work`).
  fn require_level(viewport: &RenderViewport, work: &str) -> XrfResult<RenderSceneId> {
    viewport
      .get_shown_scene()
      .ok_or_else(|| XrfError::invalid(format!("Viewport {} shows no level to {work}", viewport.get_id().0)))
  }
}
