/// Patrol of the actor's level as `patrol list` lists it: name, point count and how far its nearest point is.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GamePatrolListRow {
  pub(crate) name: String,
  pub(crate) points: usize,
  /// Straight distance from the actor to the patrol's nearest point.
  pub(crate) distance_m: f32,
}
