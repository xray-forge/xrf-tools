use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_offer::TimeSliceOffer;

/// Units granted to a job in one frame, from which its cost is learned.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TimeSliceGrant {
  /// First pass of the job, the key its cost is learned under.
  pub key: &'static str,
  pub passes: &'static [&'static str],
  /// Granted units.
  pub units: f32,
  /// Milliseconds per unit before any were learned.
  pub seed: f32,
}

impl TimeSliceGrant {
  /// Returns the grant of `offer`, or `None` when nothing was granted or the job names no pass.
  pub(crate) fn of(offer: &TimeSliceOffer) -> Option<Self> {
    let job: &TimeSliceJob = &offer.job;

    if offer.granted == 0 {
      return None;
    }

    job.passes.first().map(|key| Self {
      key,
      passes: job.passes,
      units: job.units * offer.granted as f32 / job.parts as f32,
      seed: job.seed,
    })
  }
}
