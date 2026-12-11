use xrf_editable_object::EditableObjectFile;

use crate::object::compile::tangent_method::TangentMethod;
use crate::object::decompile::object_inference::ObjectInference;
use crate::object::detail_parameters::DetailParameters;
use crate::provenance::object_provenance::ObjectProvenance;

/// An OGF decompiled into an editable object, and what in it was inferred rather than read.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectDecompile {
  pub object: EditableObjectFile,
  /// Each kind of inference the object carries, once, in a fixed order.
  pub inferred: Vec<ObjectInference>,
  /// The tangent method the OGF's basis was made with, by the exporter its description names, which a compile follows
  /// to give the basis back.
  pub tangents: TangentMethod,
  /// What a detail model decompiled carried beside its geometry, which a compile back into a `.dm` writes again; `None`
  /// for an OGF.
  pub detail: Option<DetailParameters>,
}

impl ObjectDecompile {
  /// What the sidecar beside the object records of it.
  pub fn get_provenance(&self) -> ObjectProvenance {
    ObjectProvenance::new(self.inferred.clone(), self.tangents).with_detail(self.detail)
  }
}
