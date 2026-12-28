use serde::Serialize;
use xray_object_rawdata::{ObjectInference, ObjectProvenance};

/// Provenance of a decompiled object, read from its sidecar.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectedObjectProvenance {
  /// Values the decompiler inferred or defaulted instead of reading.
  pub inferred: Vec<ObjectInference>,
}

impl From<&ObjectProvenance> for SelectedObjectProvenance {
  fn from(provenance: &ObjectProvenance) -> Self {
    Self {
      inferred: provenance.inferred.clone(),
    }
  }
}
