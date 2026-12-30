use xrf_game_objects::ObjectId;

use crate::active::effect_source::EffectSource;
use crate::definition::effect_id::EffectId;
use crate::system::effect_event_kind::EffectEventKind;

/// Change of an effect on a creature, for scripts and the HUD.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EffectEvent {
  pub kind: EffectEventKind,
  pub target: ObjectId,
  pub effect: EffectId,
  /// Cause of the effect that changed. For a replaced one that is its own cause, not that of its successor.
  pub source: EffectSource,
}
