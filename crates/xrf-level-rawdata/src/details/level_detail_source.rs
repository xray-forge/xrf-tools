use xrf_level::DetailModel;

/// A library detail object a level's detail models are matched against.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LevelDetailSource {
  /// The object's reference under its library root.
  pub(crate) reference: String,
  /// The model the object exports, its coordinates those of its own texture.
  pub(crate) model: DetailModel,
}
