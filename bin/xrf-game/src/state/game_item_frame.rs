use xrf_game_inventory::ItemPlace;
use xrf_game_objects::ObjectId;

/// An item an owner holds, as its inventory window and `inventory` show it: id, section, where it is, what it weighs
/// and, for an eatable, the uses it has left.
#[derive(Clone, Debug, PartialEq)]
pub struct GameItemFrame {
  pub id: ObjectId,
  pub section: String,
  pub place: ItemPlace,
  pub weight_kg: f32,
  /// `None` for an item that is not eatable.
  pub uses_left: Option<u8>,
}

impl GameItemFrame {
  /// Says an eatable's uses left, `1 use left` or `N uses left`; `None` for an item that is not eatable.
  pub(crate) fn describe_uses(&self) -> Option<String> {
    self.uses_left.map(|uses| match uses {
      1 => String::from("1 use left"),
      uses => format!("{uses} uses left"),
    })
  }
}
