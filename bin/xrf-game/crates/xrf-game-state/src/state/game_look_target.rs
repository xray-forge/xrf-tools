use xrf_game_objects::ObjectId;

/// What the player looks at, which its use key acts on (X-Ray's `m_pObjectWeLookingAt`): a free-standing item to take,
/// or a holder to search in the search window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameLookTarget {
  Item(ObjectId),
  Holder(ObjectId),
}
