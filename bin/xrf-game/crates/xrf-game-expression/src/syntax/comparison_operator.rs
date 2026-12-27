use std::cmp::Ordering;

/// Operator between a fact and the value it is compared with.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ComparisonOperator {
  Equal,
  NotEqual,
  Less,
  LessOrEqual,
  Greater,
  GreaterOrEqual,
}

impl ComparisonOperator {
  /// Returns whether the operator compares by order, which only numbers have.
  pub(crate) fn is_ordering(self) -> bool {
    !matches!(self, Self::Equal | Self::NotEqual)
  }

  /// Returns whether the operator accepts `order`, that of the left side to the right.
  pub(crate) fn accepts(self, order: Ordering) -> bool {
    match self {
      Self::Equal => order.is_eq(),
      Self::NotEqual => order.is_ne(),
      Self::Less => order.is_lt(),
      Self::LessOrEqual => order.is_le(),
      Self::Greater => order.is_gt(),
      Self::GreaterOrEqual => order.is_ge(),
    }
  }
}
