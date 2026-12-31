use crate::rigid::falling::Falling;
use crate::rigid::step_bounds::StepBounds;

/// Group of bodies that fall near enough to touch within a step, and so fall in one world. Bodies of different clusters
/// cannot touch, so clusters step independently and in parallel.
pub(crate) struct FallingCluster<'step, T> {
  pub(crate) falling: Vec<&'step mut T>,
  /// Box each stays within over the step. They are not merged into one, which would also cover the space between them.
  bounds: Vec<StepBounds>,
}

impl<'step, T: Falling> FallingCluster<'step, T> {
  /// Splits `falling` into clusters for the next `step` seconds. The order of the clusters and of the bodies in each
  /// depends only on the order given.
  pub(crate) fn split(falling: &'step mut [T], step: f32) -> Vec<Self> {
    let mut clusters: Vec<Self> = Vec::new();

    for body in falling {
      let bounds: StepBounds = body.find_bounds(step);
      let (met, apart): (Vec<Self>, Vec<Self>) = clusters.into_iter().partition(|cluster| cluster.meets(&bounds));

      clusters = apart;

      let mut joined: Self = Self {
        falling: Vec::new(),
        bounds: Vec::new(),
      };

      for cluster in met {
        joined.falling.extend(cluster.falling);
        joined.bounds.extend(cluster.bounds);
      }

      joined.falling.push(body);
      joined.bounds.push(bounds);
      clusters.push(joined);
    }

    clusters
  }

  /// Returns whether one of the bodies may touch something within `bounds`.
  pub(crate) fn meets(&self, bounds: &StepBounds) -> bool {
    self.bounds.iter().any(|own| own.meets(bounds))
  }
}
