use xrf_game_objects::ObjectId;

use crate::item::item_place::ItemPlace;

/// Item that its owner wears, in a slot of worn gear or on the belt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WornItem {
  pub item: ObjectId,
  pub place: ItemPlace,
  /// Part of its modifiers that counts: all of them in a slot, and the item's condition on the belt, as X-Ray weighs an
  /// artefact by `GetCondition`.
  pub share: f32,
}
