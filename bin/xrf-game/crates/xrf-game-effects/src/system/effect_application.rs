use xrf_game_objects::ObjectId;

use crate::active::effect_source::EffectSource;
use crate::definition::effect_id::EffectId;

/// Effects to put on a creature together, in order, and what puts them on.
#[derive(Clone, Copy, Debug)]
pub struct EffectApplication<'a> {
  pub target: ObjectId,
  pub effects: &'a [EffectId],
  pub source: &'a EffectSource,
}
