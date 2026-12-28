use crate::graph::level_id::LevelId;

/// Level of the world graph: its id, name and config section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphLevel {
  pub id: LevelId,
  pub name: String,
  pub section: String,
}
