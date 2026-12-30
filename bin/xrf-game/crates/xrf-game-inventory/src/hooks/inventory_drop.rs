use xrf_game_objects::ObjectId;

/// Drop requested by an owner's command, as the `inventory.drop` guard sees it before anything moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InventoryDrop {
  pub owner: ObjectId,
  /// Item that the owner holds.
  pub item: ObjectId,
  /// Whether the game's own rule allows the drop. It refuses quest items, and the item in hand from a slot that keeps
  /// it.
  pub is_allowed: bool,
}
