use xrf_game_objects::ObjectId;

/// What the use key looks at: a free-standing item to take, or a holder to search in the loot window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameLookTarget {
  Item(ObjectId),
  Holder(ObjectId),
}
