use std::sync::Arc;

use serde::Serialize;

use crate::config::bone_hit_scales::BoneHitScales;
use crate::config::creature_condition::CreatureCondition;
use crate::config::hit_immunities::HitImmunities;
use crate::config::skin_armor::SkinArmor;

/// What a creature section gives its hits, as `CEntityAlive::Load` and the creature's `reload` read it: its condition,
/// its immunities, its bones' hit scales and, for a monster, its hide. Sections sharing an immunities or damage section
/// share its reading.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct CreatureHealthConfig {
  pub condition: CreatureCondition,
  pub immunities: Arc<HitImmunities>,
  pub hit_scales: Arc<BoneHitScales>,
  /// A monster's hide, its `protections_sect`'s or the default every `CBaseMonster` starts with; `None` for a creature
  /// that is no monster.
  pub skin: Option<SkinArmor>,
}
