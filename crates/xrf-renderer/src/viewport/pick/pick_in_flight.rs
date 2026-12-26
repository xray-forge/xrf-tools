use crate::viewport::pick::pending_pick::PendingPick;
use crate::viewport::pick::pick_unprojection::PickUnprojection;

/// Drawn pick awaiting readback, with its readback slot, unprojection data and frame.
pub(crate) struct PickInFlight {
  pub pick: PendingPick,
  pub slot: usize,
  pub unprojection: PickUnprojection,
  pub frame: u64,
}
