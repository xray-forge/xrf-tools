use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;
use crate::id::object_id::ObjectId;

/// Squad member row naming its squad (`CSE_ALifeMonsterAbstract::m_group_id`). Members switch and update only through
/// their squad.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectMember {
  pub group: ObjectId,
}

impl StateDigest for ObjectMember {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { group } = self;

    group.digest(hasher);
  }
}
