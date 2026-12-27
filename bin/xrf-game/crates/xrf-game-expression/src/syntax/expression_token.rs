use crate::syntax::expression_token_kind::ExpressionTokenKind;

/// Token of a condition's text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ExpressionToken<'t> {
  pub(crate) kind: ExpressionTokenKind,
  pub(crate) text: &'t str,
  /// Byte offset of its start.
  pub(crate) start: usize,
}

impl ExpressionToken<'_> {
  /// Returns the byte offset after its last character.
  pub(crate) fn get_end(&self) -> usize {
    self.start + self.text.len()
  }

  /// Returns whether it may be compared with or given to a function.
  pub(crate) fn is_value(&self) -> bool {
    matches!(
      self.kind,
      ExpressionTokenKind::Name | ExpressionTokenKind::Number | ExpressionTokenKind::True | ExpressionTokenKind::False
    )
  }
}
