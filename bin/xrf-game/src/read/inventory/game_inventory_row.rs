use xrf_game_inventory::ItemPlace;

/// Item an owner holds as `inventory` lists it: id, section, where it is, what it weighs and, for an eatable, the uses
/// it has left.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameInventoryRow {
  pub id: u64,
  pub section: String,
  pub place: ItemPlace,
  pub weight_kg: f32,
  /// `None` for an item that is not eatable.
  pub uses_left: Option<u8>,
}
