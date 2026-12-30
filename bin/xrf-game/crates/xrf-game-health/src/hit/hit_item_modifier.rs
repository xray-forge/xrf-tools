use xrf_game_attributes::AttributeModifier;
use xrf_game_objects::{EntityName, ObjectId};

/// Modifier of a worn item that took part in a stage of a hit, at the strength it had then.
#[derive(Clone, Debug, PartialEq)]
pub struct HitItemModifier {
  pub item: ObjectId,
  pub entity: EntityName,
  pub modifier: AttributeModifier,
}
