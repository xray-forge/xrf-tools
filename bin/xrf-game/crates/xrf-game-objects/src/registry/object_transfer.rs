use xrf_game_serialization::StateSerialize;

use crate::id::object_id::ObjectId;
use crate::record::entity_name::EntityName;

/// Change of an object's holder in play: taken, given, dropped, or gone with the object. What the object carries goes
/// with it, and each has a transfer of its own between the same two.
///
/// It names who carried the object and who does now, and not the bag it was in. An object that only moves within what
/// one carries, as out of its bag, has the same one for both.
#[derive(Clone, Debug, Eq, PartialEq, StateSerialize)]
pub struct ObjectTransfer {
  #[state(required)]
  pub object: ObjectId,
  /// Entity of the object, kept because one used up has no record left.
  #[state(required)]
  pub entity: EntityName,
  /// Who carried it before, if anything did ([`ObjectRegistry::find_carrier`](crate::ObjectRegistry::find_carrier)).
  pub from: Option<ObjectId>,
  /// Who carries it now, if anything does.
  pub to: Option<ObjectId>,
}
