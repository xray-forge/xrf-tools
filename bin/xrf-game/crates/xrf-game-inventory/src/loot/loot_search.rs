use xrf_game_objects::ObjectId;

/// One owner searching another holder, as the actor menu's dead body search pairs them (`CUIActorMenu`'s partner or
/// box).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LootSearch {
  /// Who searches: an owner keeping an inventory, alive.
  pub looter: ObjectId,
  /// What is searched: an inventory box or a dead owner's body.
  pub holder: ObjectId,
}
