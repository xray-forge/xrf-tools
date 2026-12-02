/// A job offered to a frame's `TimeSliceScheduler`, which asks whether it was granted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TimeSliceTicket {
  pub(crate) frame: u64,
  pub(crate) index: usize,
}
