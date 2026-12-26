/// Level of the game graph: its id, name and config section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameGraphLevel {
  pub id: u8,
  pub name: String,
  pub section: String,
}
