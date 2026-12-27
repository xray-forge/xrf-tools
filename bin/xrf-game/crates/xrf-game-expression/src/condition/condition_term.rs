use crate::condition::condition_test::ConditionTest;

/// Term of a condition: a test with its text.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ConditionTerm {
  /// Text as written, such as `artefacts_brought >= 3`.
  pub(crate) text: String,
  pub(crate) test: ConditionTest,
}
