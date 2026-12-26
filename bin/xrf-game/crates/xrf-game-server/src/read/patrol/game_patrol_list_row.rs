/// Patrol of the actor's level, as `patrol list` shows it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GamePatrolListRow {
  pub(crate) name: String,
  pub(crate) points: usize,
  /// Straight distance from the actor to the nearest point, in metres.
  pub(crate) distance_m: f32,
}
