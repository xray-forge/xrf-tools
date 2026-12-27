use xrf_game_serialization::StateSerialize;

use crate::id::object_id::ObjectId;

/// Change of an object's holder in play: taken, given, dropped, or gone with the object.
#[derive(Clone, Debug, Eq, PartialEq, StateSerialize)]
pub struct ObjectTransfer {
  #[state(required)]
  pub object: ObjectId,
  /// Section of the object, kept because one used up has no record left.
  pub section: String,
  /// Holder it left, if it had one.
  pub from: Option<ObjectId>,
  /// Holder it went to, if any.
  pub to: Option<ObjectId>,
}
