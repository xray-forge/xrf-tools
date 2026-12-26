use crate::crowd::crowd::Crowd;
use crate::crowd::crowd_body::CrowdBody;
use crate::navigation::navigation_grid::NavigationGrid;

/// Inputs of a creature's avoidance: the ground it walks, the crowd, its body, and the bodies near it, nearest first.
#[derive(Clone, Copy)]
pub(crate) struct AvoidanceContext<'a> {
  pub(crate) grid: &'a NavigationGrid,
  pub(crate) crowd: &'a Crowd,
  pub(crate) body: &'a CrowdBody,
  pub(crate) neighbours: &'a [&'a CrowdBody],
  /// Whether the creature has been blocked for long, which makes it prefer moving to waiting.
  pub(crate) is_impatient: bool,
}
