use serde::Serialize;
use xrf_object_rawdata::{ObjectInference, ObjectProvenance};

/// What a decompiled object's sidecar says of it, so it is never taken for an authored one.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectedObjectProvenance {
  /// What the decompiler inferred or defaulted rather than read.
  pub inferred: Vec<ObjectInference>,
}

impl From<&ObjectProvenance> for SelectedObjectProvenance {
  fn from(provenance: &ObjectProvenance) -> Self {
    Self {
      inferred: provenance.inferred.clone(),
    }
  }
}
