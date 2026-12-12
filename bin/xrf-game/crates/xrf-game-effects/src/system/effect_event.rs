use xrf_game_objects::ObjectId;

use crate::definition::effect_id::EffectId;

/// What became of an effect on a creature, for scripts and the HUD.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EffectEvent {
  /// Put on, or its changes made where it is instant.
  Applied { target: ObjectId, effect: EffectId },
  /// Taken off by an effect of another definition in its stack group.
  Replaced { target: ObjectId, effect: EffectId },
  /// Its time ran out.
  Expired { target: ObjectId, effect: EffectId },
}
