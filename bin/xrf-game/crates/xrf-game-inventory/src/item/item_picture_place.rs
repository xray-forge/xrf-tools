use serde::Serialize;
use xrf_game_definition::Definition;

/// Where an item's picture lies on the inventory sheet, in cells from its top left corner.
#[derive(Clone, Copy, Debug, Definition, Eq, PartialEq, Serialize)]
pub struct ItemPicturePlace {
  /// The column of its first cell, from 0.
  pub column: u32,
  /// The row of its first cell, from 0.
  pub row: u32,
}
