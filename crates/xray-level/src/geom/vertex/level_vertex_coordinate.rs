use serde::Serialize;

/// Offset of a base texture coordinate and the kind of element holding it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelVertexCoordinate {
  pub(crate) offset: u16,
  pub(crate) is_tree: bool,
}
