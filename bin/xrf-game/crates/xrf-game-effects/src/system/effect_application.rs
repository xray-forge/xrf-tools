use xrf_game_objects::ObjectId;

use crate::definition::effect_id::EffectId;

/// Effects to put on a creature at once, in order, and the stable key of what puts them on: the section of the item
/// used.
#[derive(Clone, Copy, Debug)]
pub struct EffectApplication<'a> {
  pub target: ObjectId,
  pub effects: &'a [EffectId],
  pub source: &'a str,
}
