/// Hook point kind, as scripts see it beside the name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HookKind {
  /// Notified afterwards in id order; cannot change anything.
  Event,
  /// Asked before an action; may refuse it, and allow one the game's rule refuses where it is told the rule's answer.
  Guard,
  /// Given a value; may change it.
  Modifier,
  /// Condlist condition (`=name(...)`, `!name(...)`).
  Condition,
  /// Condlist effect (`%=name(...)%`), run when its branch is taken.
  Effect,
}

impl HookKind {
  /// Returns the kind name: `event`, `guard`, `modifier`, `condition` or `effect`.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Event => "event",
      Self::Guard => "guard",
      Self::Modifier => "modifier",
      Self::Condition => "condition",
      Self::Effect => "effect",
    }
  }
}
