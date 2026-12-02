use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;
use crate::id::object_id::ObjectId;

/// Squad row (`CSE_ALifeOnlineOfflineGroup`): members, commander first, and assigned smart terrain
/// (`sim_squad_scripted.smart_id`), if any.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObjectGroup {
  pub members: Vec<ObjectId>,
  pub smart: Option<ObjectId>,
}

impl StateDigest for ObjectGroup {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { members, smart } = self;

    members.digest(hasher);
    smart.digest(hasher);
  }
}
