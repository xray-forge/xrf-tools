use xray_editable_object::EditableObjectFile;

use crate::object::compile::tangent_method::TangentMethod;
use crate::object::decompile::object_inference::ObjectInference;
use crate::object::detail_parameters::DetailParameters;
use crate::provenance::object_provenance::ObjectProvenance;

/// Editable object decompiled from a compiled model, with the list of what was inferred rather than read.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectDecompile {
  pub object: EditableObjectFile,
  /// Each kind of inference in the object, once, in a fixed order.
  pub inferred: Vec<ObjectInference>,
  /// Tangent method of the source, by the exporter named in its description.
  ///
  /// A compile follows it to give the basis back.
  pub tangents: TangentMethod,
  /// Flags and scale range of a source detail model, written again by a compile into a `.dm`.
  ///
  /// `None` for any other source.
  pub detail: Option<DetailParameters>,
}

impl ObjectDecompile {
  /// Returns the provenance recorded in the sidecar of the object.
  pub fn get_provenance(&self) -> ObjectProvenance {
    ObjectProvenance::new(self.inferred.clone(), self.tangents).with_detail(self.detail)
  }
}
