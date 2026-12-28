/// Whether a call names an entity before its parameters.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExpressionEntityArgument {
  /// Never: the function is about the world.
  None,
  Required,
  /// When it has more arguments than the function has `parameters`.
  Optional {
    parameters: usize,
  },
}

impl ExpressionEntityArgument {
  /// Returns whether the first of a call's arguments, `count` in all, is the entity. A required one may be missing.
  pub(crate) fn is_given(self, count: usize) -> bool {
    match self {
      Self::None => false,
      Self::Required => true,
      Self::Optional { parameters } => count > parameters,
    }
  }
}
