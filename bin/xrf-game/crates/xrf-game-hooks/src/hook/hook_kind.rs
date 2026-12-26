/// Kind of a hook point, as scripts see it beside the name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HookKind {
  /// Notified after the step in id order; cannot change anything.
  Event,
  /// Called before an action, which it may refuse; it may also allow a refused one when it receives the game's answer.
  Guard,
  /// Receives a value and may change it.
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
