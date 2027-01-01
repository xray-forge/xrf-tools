use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_owner::TimeSliceOwner;

/// Job offered to this frame's scheduler, with its owner, wait and grant.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TimeSliceOffer {
  pub owner: TimeSliceOwner,
  pub job: TimeSliceJob,
  /// Frames waited so far.
  pub waited: u32,
  pub is_withdrawn: bool,
  /// Granted parts, zero until granted.
  pub granted: u32,
}

impl TimeSliceOffer {
  /// Returns whether the job has waited as long as it may.
  pub(crate) fn is_overdue(&self) -> bool {
    !self.job.is_now() && self.waited >= self.job.wait_most
  }

  /// Returns whether the job waited past its limit; such a job is not deferred again.
  pub(crate) fn is_late(&self) -> bool {
    !self.job.is_now() && self.waited > self.job.wait_most
  }

  /// Returns the frames waited past the limit.
  pub(crate) fn get_overrun(&self) -> u32 {
    self.waited.saturating_sub(self.job.wait_most)
  }

  /// Returns the share of the wait that will be used by the end of this frame.
  pub(crate) fn get_urgency(&self) -> f32 {
    (self.waited + 1) as f32 / self.job.wait_most.max(1) as f32
  }
}
