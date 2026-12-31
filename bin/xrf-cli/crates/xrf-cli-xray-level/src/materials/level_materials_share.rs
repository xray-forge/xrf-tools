use serde::Serialize;

/// Game material and its share of a surface's covered area.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelMaterialsShare {
  /// Material id in `gamemtl.xr`, as the collision form stores it.
  pub id: u16,
  /// Material name, if the roots hold a library that names it.
  pub name: Option<String>,
  pub share: f64,
}
