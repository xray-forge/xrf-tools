use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::bone_hit_scales::BoneHitScales;
use crate::definition::creature_condition::CreatureCondition;
use crate::definition::creature_health_kind::CreatureHealthKind;
use crate::definition::skin_armor::SkinArmor;

/// How creatures of a sort take hits, bleed and heal.
#[derive(Clone, Debug, Default, Definition, PartialEq, Serialize)]
#[definition(kind = CreatureHealthKind)]
pub struct CreatureHealthDefinition {
  /// What hits, wounds and time do to its health.
  pub condition: CreatureCondition,
  /// How hits count on each of its bones.
  pub hit_scales: BoneHitScales,
  /// Its hide, which every bullet meets; without it, bullets strike it whole.
  pub skin: Option<SkinArmor>,
}
