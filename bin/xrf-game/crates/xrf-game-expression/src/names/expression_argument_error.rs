/// Problem in the arguments of a function.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpressionArgumentError {
  /// Zero-based index among the arguments given to be bound, past the last when one is missing.
  pub argument: usize,
  /// Reason, phrased with the function as its subject.
  pub message: String,
}
