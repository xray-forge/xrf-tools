use xrf_game_objects::EntityName;

/// New content of quick slot `slot`, numbered from 1. `None` as `entity` empties it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuickSlotChange {
  pub slot: u8,
  pub entity: Option<EntityName>,
}
