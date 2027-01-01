use xrf_level_source::UnreadableLevelFile;

/// Annotations of a map, drawn.
#[derive(Debug)]
pub(crate) struct DrawnAnnotations {
  pub svg: String,
  /// Files of the level whose objects are asked for and not marked, as they do not read.
  pub unreadable: Vec<UnreadableLevelFile>,
}
