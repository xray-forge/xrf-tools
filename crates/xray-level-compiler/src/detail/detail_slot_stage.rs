use crate::detail::detail_slot_outcome::DetailSlotOutcome;
use crate::light::point::light_plan::LightPlan;

/// Stage of a slot after planning: finished without rays, or waiting for its shadow rays.
pub enum DetailSlotStage {
  Met(DetailSlotOutcome),
  Planned(Box<LightPlan>),
}
