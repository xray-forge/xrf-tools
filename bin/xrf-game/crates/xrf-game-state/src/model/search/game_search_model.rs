use xrf_math::glam::Vec3;

use crate::model::inventory::game_item_model::GameItemModel;

/// Holder the player searches: an open inventory box, or a dead stalker or trader within reach, that the search rule
/// admits.
///
/// The `inventory.search` guard is only asked when items move.
#[derive(Clone, Debug, PartialEq)]
pub struct GameSearchModel {
  /// Title of the search window: the record's name, or its section when unnamed.
  pub name: String,
  /// Position in engine space.
  pub position: Vec3,
  /// Held items in insertion order, with places for a body and without for a box.
  pub items: Vec<GameItemModel>,
}
