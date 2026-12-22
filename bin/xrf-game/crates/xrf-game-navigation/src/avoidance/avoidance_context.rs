use crate::crowd::crowd::Crowd;
use crate::crowd::crowd_body::CrowdBody;
use crate::navigation::navigation_grid::NavigationGrid;

/// What a creature avoids others over: the ground it walks, the crowd, its body in it, and the bodies near it, the
/// nearest first.
#[derive(Clone, Copy)]
pub(crate) struct AvoidanceContext<'a> {
  pub(crate) grid: &'a NavigationGrid,
  pub(crate) crowd: &'a Crowd,
  pub(crate) body: &'a CrowdBody,
  pub(crate) neighbours: &'a [&'a CrowdBody],
  /// Whether it has been blocked for long, so it would sooner go somewhere than wait.
  pub(crate) is_impatient: bool,
}
