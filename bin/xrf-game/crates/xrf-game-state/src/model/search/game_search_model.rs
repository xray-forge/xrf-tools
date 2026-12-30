use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::model::inventory::game_item_model::GameItemModel;

/// Holder the player searches, which the search rule admits: an open inventory box or a dead creature within reach, or
/// a bag that the player carries or finds there.
///
/// The `inventory.search` guard is only asked when items move.
#[derive(Clone, Debug, PartialEq)]
pub struct GameSearchModel {
  /// Title of the search window: the record's name, or its entity when unnamed.
  pub name: String,
  /// Position in engine space.
  pub position: Vec3,
  /// Held items in insertion order, with places for a body or in the slots of a bag, and without for a box.
  pub items: Vec<GameItemModel>,
  /// Holder, then each object that holds it in turn. None of them can be put into it.
  pub path: Vec<ObjectId>,
  /// Whether the one who searches carries the holder, so that items it may not give away go into it too.
  pub is_own: bool,
}
