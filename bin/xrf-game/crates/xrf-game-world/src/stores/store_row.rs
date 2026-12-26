use xrf_game_archive::Archived;
use xrf_game_objects::ObjectId;

/// Value of a store with its object's id, which an id of an earlier generation does not match, and the tick of its last
/// change.
///
/// Its digest holds the id, the change tick, then the value.
#[derive(Clone, Debug, PartialEq, Eq, Archived)]
pub(crate) struct StoreRow<T> {
  #[archived(required)]
  pub(crate) id: ObjectId,
  pub(crate) changed_tick: u64,
  #[archived(required)]
  pub(crate) value: T,
}
