use serde::{Deserialize, Serialize};

use crate::surfaces::level_compiler_shader_reason::LevelCompilerShaderReason;

/// Compiler shader chosen for the surfaces of one engine shader with the same evidence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelCompilerShaderChoice {
  pub engine_shader: String,
  /// Whether the faces lie on collision faces.
  pub collision: bool,
  /// Whether the vertices store a baked colour instead of lightmap coordinates.
  pub vertex_lighting: bool,
  pub compiler_shader: String,
  pub reason: LevelCompilerShaderReason,
  /// Number of library surfaces that pair the engine shader with it.
  pub pairings: usize,
}
