use xrf_game_archive::Archived;
use xrf_game_objects::ObjectId;

/// A store's value with its object's id and the tick it last changed on, so lookups by an older generation of the
/// slot find nothing.
///
/// Its digest writes the id, the change tick, then the value.
#[derive(Clone, Debug, PartialEq, Eq, Archived)]
pub(crate) struct StoreRow<T> {
  #[archived(required)]
  pub(crate) id: ObjectId,
  pub(crate) changed_tick: u64,
  #[archived(required)]
  pub(crate) value: T,
}
