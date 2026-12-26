use xrf_game_objects::ObjectId;

use crate::attribute::attribute_id::AttributeId;

/// Instant change to an attribute of one creature that another system keeps (`AttributeBase::Owned`): health, stamina
/// or wounds (`CEntityCondition::ApplyInfluence`).
///
/// Effects create these changes. Each system takes the changes to its own attributes and adds `amount`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CreatureAttributeChange {
  pub creature: ObjectId,
  pub attribute: AttributeId,
  pub amount: f32,
}
