use xrf_game_objects::ObjectId;

/// What the inspector reads: an object by its id, or whichever object stands in a slot of the registry now, as a pick
/// on the view names an object by the slot the game's feed drew it under.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameInspectTarget {
  Id(ObjectId),
  Slot(u32),
}
