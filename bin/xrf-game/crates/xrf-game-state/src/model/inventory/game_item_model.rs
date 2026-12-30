use xrf_game_objects::{EntityName, ObjectId};

/// Item held by an owner or a box, as the inventory and search windows and the `inventory` command show it.
#[derive(Clone, Debug, PartialEq)]
pub struct GameItemModel {
  pub id: ObjectId,
  pub entity: EntityName,
  /// Name of its slot, or of the pack; `None` for an item in a box or loose in a bag.
  pub place: Option<String>,
  pub weight_kg: f32,
  /// Number of items it holds itself; `None` for an item that can hold none.
  pub contents: Option<usize>,
  /// Uses left; `None` for an item that is not eatable.
  pub uses_left: Option<u8>,
  /// Whether the owner may neither drop the item nor put it away (`Inventory::is_kept`).
  pub is_kept: bool,
}

impl GameItemModel {
  /// Formats the uses left, `1 use left` or `N uses left`; `None` for an item that is not eatable.
  pub fn describe_uses(&self) -> Option<String> {
    self.uses_left.map(|uses| match uses {
      1 => String::from("1 use left"),
      uses => format!("{uses} uses left"),
    })
  }
}
