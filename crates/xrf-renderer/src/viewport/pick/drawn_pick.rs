use crate::viewport::pick::pending_pick::PendingPick;
use crate::viewport::pick::pick_unprojection::PickUnprojection;

/// Pick drawn in a viewport's current frame, with the data to unproject its depth.
pub(crate) struct DrawnPick {
  pub pick: PendingPick,
  pub unprojection: PickUnprojection,
}
