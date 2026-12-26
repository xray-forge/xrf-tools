use serde::Serialize;

/// One item a community's dead may drop and the chance each drop is made, from 0 to 1 (a line of
/// `drop_items_by_communities.ltx`, which `DropManager` reads as a percentage).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeathDrop {
  pub section: String,
  pub chance: f32,
}
