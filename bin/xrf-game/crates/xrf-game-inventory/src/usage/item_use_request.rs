use xrf_game_objects::ObjectId;

/// Use of `item` by `owner` that passed the inventory's checks. The game makes it at its next tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemUseRequest {
  pub owner: ObjectId,
  pub item: ObjectId,
}
