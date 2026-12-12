use xrf_game_objects::ObjectId;

/// A use the inventory found usable now, for the game to make at its next tick: `owner` eats or drinks `item`, which a
/// quick slot resolves to the item it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemUseAsk {
  pub owner: ObjectId,
  pub item: ObjectId,
}
