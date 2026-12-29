use xrf_game_objects::EntityName;

/// Quick slot that is not empty: its number from 1, the entity, and the count the owner holds anywhere
/// (`dwfGetSameItemCount`), which may be zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameQuickModel {
  pub slot: u8,
  pub entity: EntityName,
  pub count: usize,
}
