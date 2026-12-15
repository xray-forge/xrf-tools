use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::model::inventory::game_item_model::GameItemModel;

/// A holder the player searches, as the search window shows it: an open inventory box or a dead stalker or trader
/// within reach that the inventory's search rule admits, with what it holds. The `inventory.search` guard is asked only
/// as an item moves.
#[derive(Clone, Debug, PartialEq)]
pub struct GameSearchModel {
  pub holder: ObjectId,
  /// Its record's name, else its section, which titles the search window.
  pub name: String,
  /// Where it stands in engine space.
  pub position: Vec3,
  /// What it holds in the registry's order: a body's items in their places, a box's in none.
  pub items: Vec<GameItemModel>,
}
