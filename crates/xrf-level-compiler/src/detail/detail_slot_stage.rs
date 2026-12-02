use crate::detail::detail_slot_outcome::DetailSlotOutcome;
use crate::light::point::light_plan::LightPlan;

/// Where a slot stands once planned: met already, or waiting for its shadow rays.
pub enum DetailSlotStage {
  Met(DetailSlotOutcome),
  Planned(Box<LightPlan>),
}
