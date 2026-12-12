use xrf_game_objects::ObjectId;

use crate::attribute::attribute_id::AttributeId;

/// An instant change made once to one creature's attribute that a system keeps (`AttributeBase::Owned`), as
/// `CEntityCondition::ApplyInfluence` hands each on: `amount` added to its health, stamina or wounds by the system
/// keeping it. Effects make them; each keeping system reads the tick's and takes its own attributes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CreatureAttributeChange {
  pub creature: ObjectId,
  pub attribute: AttributeId,
  pub amount: f32,
}
