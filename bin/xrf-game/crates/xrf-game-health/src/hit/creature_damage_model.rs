use crate::config::bone_protections::BoneProtections;
use crate::config::creature_health_config::CreatureHealthConfig;
use crate::config::hit_immunities::HitImmunities;
use crate::equipment::worn_armor::WornArmor;

/// What weighs one creature's hits now, as `Health` takes them: its section's config, a stalker's rank factor, its
/// visual's bone armour, the outfit and helmet it wears, the immunities in force, and the tick its last chance spares
/// it until.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatureDamageModel<'a> {
  /// The creature section's condition, immunities, bone hit scales and hide.
  pub config: &'a CreatureHealthConfig,
  /// The factor a stalker's rank takes every hit by; `None` for a creature rank does not weigh.
  pub rank_factor: Option<f32>,
  /// A stalker's bone armour against bullets from its visual; `None` without one.
  pub protections: Option<&'a BoneProtections>,
  /// The outfit, then the helmet, it wears, each a section of `HealthConfigs`'s armours.
  pub armors: Vec<WornArmor<'a>>,
  /// The immunities in force: a stalker's visual's, else the section's.
  pub immunities: &'a HitImmunities,
  /// Whether `immunities` are the visual's.
  pub is_visual_immunities: bool,
  /// The last tick a spared creature takes no harm until; `None` when not spared.
  pub spared_until: Option<u64>,
}
