use std::sync::Arc;

use crate::condition::condition_test::ConditionTest;

/// Term of a condition: a test with its text.
#[derive(Clone, Debug)]
pub(crate) struct ConditionTerm {
  /// Text as written, such as `artefacts_brought >= 3`.
  pub(crate) text: Arc<str>,
  pub(crate) test: ConditionTest,
  /// Whether it stands under an odd number of `not`s.
  pub(crate) is_negated: bool,
}
