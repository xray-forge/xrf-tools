use xrf_game_inventory::ItemPlace;
use xrf_game_objects::ObjectId;

/// An item an owner or a box holds, as the inventory and search windows and `inventory` show it: id, section, where it
/// is, what it weighs, for an eatable the uses it has left, and whether its owner keeps it.
#[derive(Clone, Debug, PartialEq)]
pub struct GameItemModel {
  pub id: ObjectId,
  pub section: String,
  /// `None` for an item standing in no place, as a box keeps its items.
  pub place: Option<ItemPlace>,
  pub weight_kg: f32,
  /// `None` for an item that is not eatable.
  pub uses_left: Option<u8>,
  /// Whether the game's rule has its owner neither drop it nor put it away (`Inventory::is_kept`).
  pub is_kept: bool,
}

impl GameItemModel {
  /// Says where the item is, `slot 3`, `belt` or `ruck`; empty for one in no place.
  pub fn describe_place(&self) -> String {
    self.place.map(|place| place.to_string()).unwrap_or_default()
  }

  /// Says an eatable's uses left, `1 use left` or `N uses left`; `None` for an item that is not eatable.
  pub fn describe_uses(&self) -> Option<String> {
    self.uses_left.map(|uses| match uses {
      1 => String::from("1 use left"),
      uses => format!("{uses} uses left"),
    })
  }
}
