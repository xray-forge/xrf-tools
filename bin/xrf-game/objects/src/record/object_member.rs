use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;
use crate::id::object_id::ObjectId;

/// A squad member's row in the members table: the squad it belongs to (`CSE_ALifeMonsterAbstract::m_group_id`). A
/// member switches and is updated through its squad, never on its own.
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
