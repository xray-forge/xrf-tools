/// Needs of a scene for the local lights' shadows beside what stands still, which decide its atlases.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct LightShadowNeeds {
  /// Whether anything sways: trees, or the casters of a drawable kind.
  pub is_swaying: bool,
  /// Whether any drawable kind casts.
  pub is_casting: bool,
}
