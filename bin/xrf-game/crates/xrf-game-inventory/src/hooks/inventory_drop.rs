use xrf_game_objects::ObjectId;

/// A drop an owner's command asks for, as the `inventory.drop` guard is told of it before anything moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InventoryDrop {
  pub owner: ObjectId,
  /// The item, which the owner holds.
  pub item: ObjectId,
  /// Whether the game's own rule lets it go: no quest item, and nothing out of a persistent slot from the hand.
  pub is_allowed: bool,
}
