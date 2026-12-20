use crate::frame::frame_upload::FrameUpload;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::static_scene::trace::static_trace::StaticTrace;

/// What building acceleration structures is named as a job; no pass of the graph times it, so its cost is fitted to the
/// frames' GPU times, which covered frames that draw nothing else measure alone.
static STRUCTURE_PASSES: [&str; 1] = ["structure build"];

impl LevelScene {
  /// Milliseconds a triangle of an acceleration structure costs to build before any frame measured one: an M-series GPU
  /// builds about 4 million a second.
  const TRIANGLE_SEED: f32 = 2.5e-4;
  /// Triangles in one part of the builds a frame is granted: what a frame without room still builds once they waited
  /// `STRUCTURE_WAIT_MOST` frames, its first structure whatever it holds.
  const TRIANGLES_PART: u64 = 16_384;
  const STRUCTURE_WAIT_MOST: u32 = 4;

  /// Makes its acceleration structures where a view of it traces rays and its static scene is traced, and brings them
  /// up to this frame's static scene, building as many of those queued as `scheduler` grants in a round of their own
  /// and settling the grant to the triangles built, as whole structures rarely meet it; let go where the static scene
  /// is not traced.
  pub(crate) fn update_trace(&mut self, upload: FrameUpload<'_>, scheduler: &mut TimeSliceScheduler) {
    if !self.statics.is_traced() {
      self.drop_trace();

      return;
    }

    let turn: &mut TimeSliceTurn = &mut self.trace_turn;
    let trace: &mut StaticTrace = self
      .trace
      .get_or_insert_with(|| StaticTrace::new(upload.device, upload.queue));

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

  /// Lets its acceleration structures go, where no view of it traces rays.
  pub(crate) fn drop_trace(&mut self) {
    self.trace = None;
  }
}
