use xrf_game_objects::{EntityName, ObjectId};

use crate::hit::hit_item_modifier::HitItemModifier;

/// Stage that changes the power of a hit, in the order a hit passes them.
#[derive(Clone, Debug, PartialEq)]
pub enum HitStage {
  /// Factor of a stalker's rank.
  Rank,
  /// Armour of a stalker's visual.
  VisualArmor,
  /// Hide of a creature, against damage types that plates stop.
  Hide,
  /// One worn armour. Each has a stage of its own, in the order of the slots.
  WornArmor { item: ObjectId, entity: EntityName },
  /// Protection from modifiers. Those of worn items are listed; those of timed effects are only in the sum.
  Protection { items: Vec<HitItemModifier> },
  /// Immunity of the creature, as modifiers change it.
  Immunity { items: Vec<HitItemModifier> },
  /// Damage taken that the game sets for the creature.
  DamageTaken,
  /// Script's `health.hit` hook.
  Script,
}
