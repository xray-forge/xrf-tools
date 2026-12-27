use crate::config::bone_protections::BoneProtections;
use crate::definition::defined_creature::DefinedCreature;
use crate::definition::hit_immunities::HitImmunities;
use crate::equipment::worn_armor::WornArmor;
use crate::hit::last_hit::LastHit;

/// Everything that weighs the hits on one creature now, and the last of them.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatureDamageModel<'a> {
  /// Health and immunity definitions of the creature's section.
  pub creature: &'a DefinedCreature,
  /// Rank factor on every hit of a stalker. `None` for a creature without ranks.
  pub rank_factor: Option<f32>,
  /// Bone armour from a stalker's visual. `None` without any.
  pub protections: Option<&'a BoneProtections>,
  /// Worn armour, the outfit first and then the helmet.
  pub armors: Vec<WornArmor<'a>>,
  /// Immunities in force: those of a stalker's visual, else those of the creature.
  pub immunities: &'a HitImmunities,
  /// Whether `immunities` come from the visual.
  pub is_visual_immunities: bool,
  /// Tick until which a spared creature takes no harm. `None` for one not spared.
  pub spared_until: Option<u64>,
  /// Hit its death would name now. `None` for one not hit since it came online.
  pub last_hit: Option<LastHit>,
}
