use xrf_game_archive::Archived;

use crate::id::object_id::ObjectId;

/// Squad member row naming its squad (`CSE_ALifeMonsterAbstract::m_group_id`). Members switch and update only through
/// their squad.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub struct ObjectMember {
  #[archived(required)]
  pub group: ObjectId,
}
