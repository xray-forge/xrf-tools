use xrf_game_serialization::StateSerialize;

use crate::record::object_schedule_kind::ObjectScheduleKind;

/// Schedule row (`CSE_ALifeSchedulable`) of an object A-Life can update while offline;
/// [`crate::ObjectRegistry::needs_update`] decides when.
#[derive(Clone, Copy, Debug, PartialEq, Eq, StateSerialize)]
pub struct ObjectSchedule {
  #[state(required)]
  pub kind: ObjectScheduleKind,
  /// Whether A-Life rather than a script controls the object (`CSE_ALifeObject::m_bDirectControl`).
  pub direct_control: bool,
  /// Tick of the last offline update; `None` before the first.
  pub updated: Option<u64>,
}
