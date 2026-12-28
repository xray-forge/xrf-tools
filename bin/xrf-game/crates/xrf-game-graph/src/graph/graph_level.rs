/// Level of the world graph: its id, name and config section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphLevel {
  pub id: u8,
  pub name: String,
  pub section: String,
}
