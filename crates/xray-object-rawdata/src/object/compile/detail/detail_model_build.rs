use xray_level::DetailModel;

/// Detail model built from an object, not yet written.
pub(crate) struct DetailModelBuild {
  pub(crate) model: DetailModel,
  /// Faces dropped by the export.
  pub(crate) dropped_faces: usize,
}
