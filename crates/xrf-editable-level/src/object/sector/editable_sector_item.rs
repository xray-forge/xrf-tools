/// Mesh of a sector, `CSectorItem`: the names of a scene object and of one mesh in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditableSectorItem {
  pub object: String,
  pub mesh: String,
}
