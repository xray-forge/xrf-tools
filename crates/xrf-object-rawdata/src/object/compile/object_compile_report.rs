use serde::Serialize;

use crate::object::compile::tangent_method::TangentMethod;

/// Result of compiling an object into a file with
/// [`ObjectCompiler::compile_to_path`](crate::ObjectCompiler::compile_to_path).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ObjectCompileReport {
  pub source: String,
  pub destination: String,
  pub children: usize,
  pub vertices: usize,
  pub faces: usize,
  /// Faces left out: degenerate once packed or, in a skeleton or a detail model, repeating a kept one.
  pub dropped_faces: usize,
  pub bones: usize,
  pub bytes: usize,
  /// Tangent method of the vertices, `actorEditor` or `mikkTSpace`, or `null` for a static visual or a detail model,
  /// which store no tangents.
  pub tangents: Option<TangentMethod>,
}
