use xrf_game_inventory::ItemPlace;

/// Item an owner holds as `inventory` lists it: id, section, where it is and what it weighs.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameInventoryRow {
  pub id: u64,
  pub section: String,
  pub place: ItemPlace,
  pub weight_kg: f32,
}
