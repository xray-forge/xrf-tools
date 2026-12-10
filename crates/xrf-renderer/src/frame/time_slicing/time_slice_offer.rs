use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_owner::TimeSliceOwner;

/// A job offered to this frame's scheduler: whose it is, how long it has waited and what it was granted.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TimeSliceOffer {
  pub owner: TimeSliceOwner,
  pub job: TimeSliceJob,
  /// Frames it has waited for a draw.
  pub waited: u32,
  pub is_withdrawn: bool,
  /// The parts of it granted; none while it is not.
  pub granted: u32,
}

impl TimeSliceOffer {
  /// Whether it waited as long as it may.
  pub(crate) fn is_overdue(&self) -> bool {
    !self.job.is_now() && self.waited >= self.job.wait_most
  }

  /// Whether it waited a frame past its limit; such a job is never deferred again.
  pub(crate) fn is_late(&self) -> bool {
    !self.job.is_now() && self.waited > self.job.wait_most
  }

  /// Frames an overdue one waited past its limit.
  pub(crate) fn get_overrun(&self) -> u32 {
    self.waited.saturating_sub(self.job.wait_most)
  }

  /// How near its deadline it stands: the share of its wait it will have used by this frame's end.
  pub(crate) fn get_urgency(&self) -> f32 {
    (self.waited + 1) as f32 / self.job.wait_most.max(1) as f32
  }
}
