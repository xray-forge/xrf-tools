use xray_level::DetailModel;

/// Library detail object to match a level's models against.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LevelDetailSource {
  /// Object's reference under its library root.
  pub(crate) reference: String,
  /// Model the object exports, with coordinates into its own texture.
  pub(crate) model: DetailModel,
}
