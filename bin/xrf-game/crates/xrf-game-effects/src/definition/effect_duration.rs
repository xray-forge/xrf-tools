use std::time::Duration;

/// How long an effect lasts once applied, Unreal's `EGameplayEffectDurationType`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EffectDuration {
  /// Its changes apply once and it is gone: food's satiety, a medkit's health.
  Instant,
  /// Its modifiers hold for this long in real seconds, as X-Ray counts a booster's `boost_time`.
  HasDuration(Duration),
  /// Its modifiers hold until its source takes it off: a worn outfit, an artefact on the belt.
  Infinite,
}
