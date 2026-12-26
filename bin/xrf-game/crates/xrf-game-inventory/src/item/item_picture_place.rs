use serde::Serialize;
use xrf_game_definition::Definition;

/// Place of an item's picture on the inventory sheet, in cells from the top left corner.
#[derive(Clone, Copy, Debug, Definition, Eq, PartialEq, Serialize)]
pub struct ItemPicturePlace {
  /// Column of the first cell, from 0.
  pub column: u32,
  /// Row of the first cell, from 0.
  pub row: u32,
}
