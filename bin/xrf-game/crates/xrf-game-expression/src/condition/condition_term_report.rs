/// Term of an evaluated condition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConditionTermReport {
  /// Text as written, without a `not` before it.
  pub text: String,
  /// Value of the fact or the call it reads, or the number a `chance` compares.
  pub value: String,
  pub holds: bool,
}
