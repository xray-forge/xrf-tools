/// Ticket for a job offered to a frame's `TimeSliceScheduler`, used to query its grant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TimeSliceTicket {
  pub(crate) frame: u64,
  pub(crate) index: usize,
}
