/// Part an entity plays in what a condition is evaluated for.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ExpressionRole {
  /// Entity it is about.
  Subject,
  /// Entity that killed the subject.
  Killer,
  /// Entity that struck the subject.
  Attacker,
}

impl ExpressionRole {
  pub const LIST: [Self; 3] = [Self::Subject, Self::Killer, Self::Attacker];

  /// Returns the word a text names it by.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Subject => "subject",
      Self::Killer => "killer",
      Self::Attacker => "attacker",
    }
  }

  /// Returns the role that `name` names, if any.
  pub(crate) fn find(name: &str) -> Option<Self> {
    Self::LIST.into_iter().find(|role| role.get_name() == name)
  }
}
