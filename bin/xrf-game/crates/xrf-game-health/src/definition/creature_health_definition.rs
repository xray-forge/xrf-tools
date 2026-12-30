use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::bone_hit_scales::BoneHitScales;
use crate::definition::creature_condition::CreatureCondition;
use crate::definition::creature_health_kind::CreatureHealthKind;
use crate::definition::skin_armor::SkinArmor;

/// Way a sort of creature takes hits, bleeds and heals.
#[derive(Clone, Debug, Default, Definition, PartialEq, Serialize)]
#[definition(kind = CreatureHealthKind)]
pub struct CreatureHealthDefinition {
  /// Effect of hits, wounds and time on health.
  pub condition: CreatureCondition,
  /// Effect of hits on each bone.
  pub hit_scales: BoneHitScales,
  /// Hide against damage types whose armour is `plates`, such as bullets. Without it, their hits strike with their
  /// whole power.
  pub skin: Option<SkinArmor>,
}
