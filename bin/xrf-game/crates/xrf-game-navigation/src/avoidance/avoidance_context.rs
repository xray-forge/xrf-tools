use xrf_navigation_mesh::{NavigationLocation, NavigationMesh};

use crate::crowd::crowd_body::CrowdBody;

/// Inputs of a creature's avoidance: the mesh it walks, its body and the ground under it, and the bodies near it,
/// nearest first.
#[derive(Clone, Copy)]
pub(crate) struct AvoidanceContext<'a> {
  pub(crate) mesh: &'a NavigationMesh,
  pub(crate) body: &'a CrowdBody,
  pub(crate) ground: NavigationLocation,
  pub(crate) neighbours: &'a [&'a CrowdBody],
  /// Metres to the turn or goal the creature heads for. It goes another way from there.
  pub(crate) turn_distance: f32,
  /// Whether the creature has been blocked for long, which makes it prefer moving to waiting.
  pub(crate) is_impatient: bool,
}
