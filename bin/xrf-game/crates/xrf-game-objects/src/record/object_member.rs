use xrf_game_serialization::StateSerialize;

use crate::id::object_id::ObjectId;

/// Squad member row naming its squad (`CSE_ALifeMonsterAbstract::m_group_id`). Members switch and update only through
/// their squad.
#[derive(Clone, Copy, Debug, PartialEq, Eq, StateSerialize)]
pub struct ObjectMember {
  #[state(required)]
  pub group: ObjectId,
}
