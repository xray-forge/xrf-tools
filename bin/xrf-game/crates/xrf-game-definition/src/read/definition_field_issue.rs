/// Problem in a field that no file holds.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DefinitionFieldIssue {
  /// Whole path of the field, empty when the problem is of the whole.
  pub path: String,
  /// Reason, phrased with the field as its subject.
  pub message: String,
}
