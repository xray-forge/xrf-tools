use xrf_game_archive::Archived;

use crate::record::object_schedule_kind::ObjectScheduleKind;

/// Schedule row: A-Life updates the object while offline (`CSE_ALifeSchedulable`) when
/// [`crate::ObjectRegistry::needs_update`] says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub struct ObjectSchedule {
  #[archived(required)]
  pub kind: ObjectScheduleKind,
  /// Whether A-Life rather than a script steers it (`CSE_ALifeObject::m_bDirectControl`).
  pub direct_control: bool,
  /// Tick of the last offline update; `None` before the first.
  pub updated: Option<u64>,
}
