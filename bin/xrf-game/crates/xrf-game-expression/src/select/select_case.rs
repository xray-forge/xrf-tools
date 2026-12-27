use crate::condition::condition::Condition;

/// Value of a [`Select`](crate::Select) with the condition that picks it.
#[derive(Clone, Debug, PartialEq)]
pub struct SelectCase<T> {
  /// `None` for a case that always holds.
  pub condition: Option<Condition>,
  pub value: T,
}
