/// Part of a condition, joining its terms.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ConditionNode {
  Constant(bool),
  /// Index of a term in its condition.
  Term(usize),
  Not(Box<Self>),
  All(Vec<Self>),
  Any(Vec<Self>),
}

impl ConditionNode {
  /// Returns whether the part holds, asking `test` for each term until the answer is decided.
  pub(crate) fn holds(&self, test: &impl Fn(usize) -> bool) -> bool {
    match self {
      Self::Constant(value) => *value,
      Self::Term(term) => test(*term),
      Self::Not(part) => !part.holds(test),
      Self::All(parts) => parts.iter().all(|part| part.holds(test)),
      Self::Any(parts) => parts.iter().any(|part| part.holds(test)),
    }
  }
}
