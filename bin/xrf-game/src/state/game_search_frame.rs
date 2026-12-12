use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::state::game_item_frame::GameItemFrame;

/// A holder the player may search now, as the use key and the search window find it: an open inventory box or a dead
/// stalker or trader within reach that the inventory's search rule admits, with what it holds. The `inventory.search`
/// guard is asked only as an item moves.
#[derive(Clone, Debug, PartialEq)]
pub struct GameSearchFrame {
  pub holder: ObjectId,
  /// Its record's name, else its section, which titles the search window.
  pub name: String,
  /// Where it stands in engine space, which the use key picks by.
  pub position: Vec3,
  /// What it holds in the registry's order: a body's items in their places, a box's in none.
  pub items: Vec<GameItemFrame>,
}
