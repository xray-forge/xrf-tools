use crate::condition::condition_test::ConditionTest;

/// Term of a condition: a test with its text.
#[derive(Clone, Debug)]
pub(crate) struct ConditionTerm {
  /// Text as written, such as `artefacts_brought >= 3`.
  pub(crate) text: String,
  pub(crate) test: ConditionTest,
}

impl PartialEq for ConditionTerm {
  /// Compares the texts, which decide the tests of one game's conditions.
  fn eq(&self, other: &Self) -> bool {
    self.text == other.text
  }
}
