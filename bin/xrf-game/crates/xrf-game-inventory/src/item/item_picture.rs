use serde::Serialize;
use xrf_game_definition::Definition;
use xrf_math::glam::Vec3;

use crate::item::item_picture_place::ItemPicturePlace;

/// How the inventory shows an item: the cells it takes, and where the picture over them comes from. A texture of its
/// own comes first, then one the tree renders from its model, then its place on the sheet.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct ItemPicture {
  /// Inventory cells it takes across.
  #[field(min = 1)]
  pub columns: u32,
  /// Inventory cells it takes down.
  #[field(min = 1)]
  pub rows: u32,
  /// A texture that is its picture whole, under `textures`.
  pub texture: Option<String>,
  /// Where it lies on the tree's inventory sheet.
  pub sheet: Option<ItemPicturePlace>,
  /// Whether it may be drawn from the item's model instead.
  #[field(default = true)]
  pub is_model_drawn: bool,
  /// The config section saying how its model is drawn; without it, as its category's are.
  pub model_look: Option<String>,
  /// The colour of the light an artefact's model is drawn in, as red, green and blue; without it, as any other is.
  #[field(min = 0)]
  pub light_color: Option<Vec3>,
}
