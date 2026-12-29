use serde::Serialize;
use xrf_game_objects::EntityName;

/// Item that the dead of a community may drop, with the chance of each drop from 0 to 1. It is a line of
/// `drop_items_by_communities.ltx`, which `DropManager` reads as a percentage.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeathDrop {
  pub entity: EntityName,
  pub chance: f32,
}
