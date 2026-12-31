#[derive(Clone, Copy)]
pub(crate) enum SamplerKind {
  Filtering,
  NonFiltering,
  Comparison,
}

impl SamplerKind {
  /// Words for a sampler's kind.
  pub(super) const WORDS: &[&str] = &["filtering", "non_filtering", "comparison"];
}
