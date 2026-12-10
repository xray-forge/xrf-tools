use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_offer::TimeSliceOffer;

/// What a frame was granted of the jobs one pass names, which their cost is learned from.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TimeSliceGrant {
  /// The first of its passes, which its cost is learned under.
  pub key: &'static str,
  pub passes: &'static [&'static str],
  /// The units drawn.
  pub units: f32,
  /// Milliseconds a unit costs before any was learned.
  pub seed: f32,
}

impl TimeSliceGrant {
  /// What `offer` was granted; none where it was granted nothing, or names no pass its cost could be learned under.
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
