/// State of a creature that a hit lands on, which decides whether it takes the harm.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HitTargetState {
  /// It takes the harm, even when it dies of it.
  Alive,
  /// Its last chance kept it from the loss of health, but not from the rest of the harm.
  Spared,
  /// It was dead before the hit, which takes no health, opens no wound and adds to no attribute.
  Dead,
}
