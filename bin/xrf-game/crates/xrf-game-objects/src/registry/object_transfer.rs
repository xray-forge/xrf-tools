use xrf_game_serialization::StateSerialize;

use crate::id::object_id::ObjectId;
use crate::record::entity_name::EntityName;

/// Change of an object's holder in play: taken, given, dropped, or gone with the object. What the object carries goes
/// with it, and each has a transfer of its own between the same holders.
#[derive(Clone, Debug, Eq, PartialEq, StateSerialize)]
pub struct ObjectTransfer {
  #[state(required)]
  pub object: ObjectId,
  /// Entity of the object, kept because one used up has no record left.
  #[state(required)]
  pub entity: EntityName,
  /// Holder it left, if it had one.
  pub from: Option<ObjectId>,
  /// Holder it went to, if any.
  pub to: Option<ObjectId>,
}
