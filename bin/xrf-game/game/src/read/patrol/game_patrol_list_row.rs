/// Patrol of the actor's level as `patrol_list` lists it: name, point count and how far its nearest point is.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GamePatrolListRow {
  pub name: String,
  pub points: usize,
  /// Straight distance from the actor to the patrol's nearest point.
  pub distance_m: f32,
}
