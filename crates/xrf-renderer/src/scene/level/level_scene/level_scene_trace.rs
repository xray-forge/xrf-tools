use crate::frame::frame_upload::FrameUpload;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::static_scene::trace::static_trace::StaticTrace;

/// Job name of building acceleration structures. No pass of the graph times it, so its cost is fitted to whole-frame
/// GPU times, which only covered frames measure alone.
static STRUCTURE_PASSES: [&str; 1] = ["structure build"];

impl LevelScene {
  /// Seed cost of building one triangle in milliseconds; an M-series GPU builds about 4 million a second.
  const TRIANGLE_SEED: f32 = 2.5e-4;
  /// Triangles in one part of a frame's grant. A frame without room still builds this much once the builds waited
  /// `STRUCTURE_WAIT_MOST` frames, and always at least one whole structure.
  const TRIANGLES_PART: u64 = 16_384;
  const STRUCTURE_WAIT_MOST: u32 = 4;

  /// Updates the acceleration structures to this frame's static scene, creating them if needed; drops them when the
  /// static scene is not traced.
  ///
  /// `scheduler` grants the builds in a round of their own. The grant is settled to the triangles actually built, since
  /// only whole structures are built.
  pub(crate) fn update_trace(&mut self, upload: FrameUpload<'_>, scheduler: &mut TimeSliceScheduler) {
    if !self.statics.is_traced() {
      self.drop_trace();

      return;
    }

    let is_undrawn: bool = self.is_drawing_skipped();
    let turn: &mut TimeSliceTurn = &mut self.trace_turn;
    let trace: &mut StaticTrace = self
      .trace
      .get_or_insert_with(|| StaticTrace::new(upload.device, upload.queue));

    trace.hold_listing(is_undrawn);

    let built: u64 = trace.update(upload, &self.statics, |triangles| {
      if triangles == 0 {
        turn.rest();

        return 0;
      }

      let parts: u32 = u32::try_from(triangles.div_ceil(Self::TRIANGLES_PART)).unwrap_or(u32::MAX);

      turn.offer(
        scheduler,
        TimeSliceJob::new_waiting(
          &STRUCTURE_PASSES,
          Self::TRIANGLE_SEED,
          triangles as f32,
          Self::STRUCTURE_WAIT_MOST,
        )
        .in_parts(parts, 1),
      );
      scheduler.grant();

      u64::from(turn.take(scheduler)) * Self::TRIANGLES_PART
    });

    self.trace_turn.settle(scheduler, built as f32);
  }

  /// Drops the acceleration structures, when no view traces rays.
  pub(crate) fn drop_trace(&mut self) {
    self.trace = None;
  }
}
