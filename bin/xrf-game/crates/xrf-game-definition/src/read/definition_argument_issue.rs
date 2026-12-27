/// Problem in the arguments of a call.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DefinitionArgumentIssue {
  /// Zero-based index of the argument, past the last one written when one is missing.
  pub argument: usize,
  /// Reason, phrased with what is called as its subject.
  pub message: String,
}
