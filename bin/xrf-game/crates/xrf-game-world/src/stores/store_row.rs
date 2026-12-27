use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;

/// Value of a store with its object's id, which an id of an earlier generation does not match, and the tick of its last
/// change.
///
/// Its digest holds the id, the change tick, then the value.
#[derive(Clone, Debug, PartialEq, Eq, StateSerialize)]
pub(crate) struct StoreRow<T> {
  #[state(required)]
  pub(crate) id: ObjectId,
  pub(crate) changed_tick: u64,
  #[state(required)]
  pub(crate) value: T,
}
