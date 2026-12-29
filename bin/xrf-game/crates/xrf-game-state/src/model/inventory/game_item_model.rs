use xrf_game_inventory::ItemPlace;
use xrf_game_objects::{EntityName, ObjectId};

/// Item held by an owner or a box, as the inventory and search windows and the `inventory` command show it.
#[derive(Clone, Debug, PartialEq)]
pub struct GameItemModel {
  pub id: ObjectId,
  pub entity: EntityName,
  /// Place of the item; `None` for an item in a box.
  pub place: Option<ItemPlace>,
  pub weight_kg: f32,
  /// Uses left; `None` for an item that is not eatable.
  pub uses_left: Option<u8>,
  /// Whether the owner may neither drop the item nor put it away (`Inventory::is_kept`).
  pub is_kept: bool,
}

impl GameItemModel {
  /// Formats the item's place as `slot 3`, `belt` or `ruck`; empty without a place.
  pub fn describe_place(&self) -> String {
    self.place.map(|place| place.to_string()).unwrap_or_default()
  }

  /// Formats the uses left, `1 use left` or `N uses left`; `None` for an item that is not eatable.
  pub fn describe_uses(&self) -> Option<String> {
    self.uses_left.map(|uses| match uses {
      1 => String::from("1 use left"),
      uses => format!("{uses} uses left"),
    })
  }
}
