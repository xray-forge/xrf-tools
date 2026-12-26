use crate::object::compile::packing_method::PackingMethod;
use crate::object::compile::tangent_method::TangentMethod;
use crate::provenance::object_provenance::ObjectProvenance;

/// Choices of [`ObjectCompiler`](crate::ObjectCompiler) where matching the Actor Editor is not the only sound answer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ObjectCompileOptions {
  pub tangents: TangentMethod,
  pub packing: PackingMethod,
}

impl ObjectCompileOptions {
  /// Returns the options recorded in the provenance sidecar of a decompiled object.
  ///
  /// They give back the tangent method of the source and keep points as they stand. An authored object has no sidecar
  /// and takes the defaults.
  pub fn following(provenance: Option<&ObjectProvenance>) -> Self {
    provenance.map_or_else(Self::default, |provenance| Self {
      tangents: provenance.tangents,
      packing: provenance.packing,
    })
  }
}
