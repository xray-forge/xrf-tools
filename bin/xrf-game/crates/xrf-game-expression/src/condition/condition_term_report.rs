/// Term of an evaluated condition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConditionTermReport {
  /// Text as written, without a `not` before it.
  pub text: String,
  /// Value of what it reads, with the entity that is compared with, if any, or the number a `chance` compares.
  pub value: String,
  pub holds: bool,
}
