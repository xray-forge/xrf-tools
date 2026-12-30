use xrf_game_objects::ObjectId;

/// Pair of an owner and the holder it searches, as in the dead body search of X-Ray's actor menu (`CUIActorMenu`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HolderSearch {
  /// Searching owner, which must be alive and keep an inventory.
  pub owner: ObjectId,
  /// Searched holder: an inventory box, the body of a dead owner, or an item that holds others.
  pub holder: ObjectId,
}
