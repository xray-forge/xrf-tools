use xrf_level::DetailModel;

/// A detail model built from an object, before it is written.
pub(crate) struct DetailModelBuild {
  pub(crate) model: DetailModel,
  /// The faces the export dropped.
  pub(crate) dropped_faces: usize,
}
