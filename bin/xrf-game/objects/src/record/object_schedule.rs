use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;
use crate::record::object_schedule_kind::ObjectScheduleKind;

/// Schedule row: A-Life updates the object while offline (`CSE_ALifeSchedulable`) when
/// [`crate::ObjectRegistry::needs_update`] says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectSchedule {
  pub kind: ObjectScheduleKind,
  /// Whether A-Life rather than a script steers it (`CSE_ALifeObject::m_bDirectControl`).
  pub direct_control: bool,
  /// Tick of the last offline update; `None` before the first.
  pub updated: Option<u64>,
}

impl StateDigest for ObjectSchedule {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      kind,
      direct_control,
      updated,
    } = self;

    kind.digest(hasher);
    direct_control.digest(hasher);
    updated.digest(hasher);
  }
}
