use serde::Serialize;
use xrf_game_definition::Definition;
use xrf_math::glam::Vec3;

use crate::item::item_picture_place::ItemPicturePlace;

/// Picture of an item in the inventory, and the cells it takes. Its own texture comes first, then an image the tree
/// renders from its model, then its place on the sheet.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct ItemPicture {
  /// Inventory cells the item takes across.
  #[field(min = 1)]
  pub columns: u32,
  /// Inventory cells the item takes down.
  #[field(min = 1)]
  pub rows: u32,
  /// Texture that holds only this picture, under `textures`.
  pub texture: Option<String>,
  /// Place of the picture on the tree's inventory sheet.
  pub sheet: Option<ItemPicturePlace>,
  /// Whether the picture may be drawn from the item's model instead.
  #[field(default = true)]
  pub is_model_drawn: bool,
  /// Config section that says how to draw the model. Without it, the model is drawn as others of the item's category.
  pub model_look: Option<String>,
  /// Red, green and blue of the light on an artefact's drawn model. Without it, the light is the same as for any other
  /// model.
  #[field(min = 0)]
  pub light_color: Option<Vec3>,
}
