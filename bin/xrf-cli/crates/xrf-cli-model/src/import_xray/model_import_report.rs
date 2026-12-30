use serde::Serialize;
use xrf_collections::{BTreeMap, BTreeSet};

use crate::import_xray::model_import_finding::ModelImportFinding;

/// Report of `model import-xray`.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ModelImportReport {
  /// Model files found under the input.
  pub(crate) checked: usize,
  /// Models written.
  pub(crate) imported: usize,
  /// Textures the written models name, whether copied now or already in place.
  pub(crate) textures: usize,
  pub(crate) vertices: usize,
  pub(crate) triangles: usize,
  /// Hit shapes of the bones of the written models.
  pub(crate) shapes: usize,
  /// Models with hit shapes that were left out, and the bones they belong to.
  pub(crate) skipped_shapes: BTreeMap<String, Vec<String>>,
  /// Textures no searched root holds, by reference in lower case.
  pub(crate) missing_textures: BTreeSet<String>,
  /// Models with texture coordinates that were not numbers, which are now zero, and the vertices that had them.
  pub(crate) repaired: BTreeMap<String, usize>,
  /// Models that were not imported, and directories that could not be read.
  pub(crate) findings: Vec<ModelImportFinding>,
}
