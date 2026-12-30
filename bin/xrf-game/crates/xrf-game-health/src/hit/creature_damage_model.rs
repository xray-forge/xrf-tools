use crate::config::bone_protections::BoneProtections;
use crate::definition::creature_condition::CreatureCondition;
use crate::definition::defined_creature::DefinedCreature;
use crate::equipment::worn_armor::WornArmor;
use crate::hit::creature_immunities::CreatureImmunities;
use crate::hit::hit_immunities_source::HitImmunitiesSource;
use crate::hit::last_hit::LastHit;

/// Everything that weighs the hits on one creature now, and the last of them.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatureDamageModel<'a> {
  /// Health and immunity definitions of the creature's entity.
  pub creature: &'a DefinedCreature,
  /// Condition in force: that of the creature, with the last chance the game may override.
  pub condition: CreatureCondition,
  /// Rank factor on every hit of a stalker. `None` for a creature without ranks.
  pub rank_factor: Option<f32>,
  /// Bone armour from a stalker's visual. `None` without any.
  pub protections: Option<&'a BoneProtections>,
  /// Worn armour, the outfit first and then the helmet.
  pub armors: Vec<WornArmor<'a>>,
  /// Immunities in force: those of a stalker's visual, else those of the creature, with those the game overrides.
  pub immunities: CreatureImmunities<'a>,
  pub immunities_source: HitImmunitiesSource,
  /// Multiplier of every hit after armour and immunity, 1 unless the game overrides it.
  pub damage_taken: f32,
  /// Tick until which a spared creature takes no harm. `None` for one not spared.
  pub spared_until: Option<u64>,
  /// Hit its death would name now. `None` for one not hit since it came online.
  pub last_hit: Option<LastHit>,
}
