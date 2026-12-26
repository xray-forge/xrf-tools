use xrf_game_objects::ObjectId;

use crate::definition::effect_id::EffectId;

/// Change of an effect on a creature, for scripts and the HUD.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EffectEvent {
  /// Effect put on, or its changes made if it is instant.
  Applied { target: ObjectId, effect: EffectId },
  /// Effect replaced by another definition of its stack group.
  Replaced { target: ObjectId, effect: EffectId },
  /// Effect whose time ran out.
  Expired { target: ObjectId, effect: EffectId },
}
