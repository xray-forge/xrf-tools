use xrf_game_objects::ObjectId;

/// Object a creature looks at, for its use key (X-Ray's `m_pObjectWeLookingAt`): a free-standing item to take, or a
/// holder to search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameLookTarget {
  Item(ObjectId),
  Holder(ObjectId),
}
