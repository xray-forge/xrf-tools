use serde::{Deserialize, Serialize};

/// Baked colour of a vertex, its `D3DCOLOR` element: red, green and blue light, and the sun term in the fourth byte
/// (`r1v_vert`, `deffer_base_flat.vs`). The hemisphere term is in the normal's fourth byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelVertexColor {
  pub r: u8,
  pub g: u8,
  pub b: u8,
  pub sun: u8,
}
