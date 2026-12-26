use crate::ragdoll::falling_ragdoll::FallingRagdoll;
use crate::ragdoll::step_bounds::StepBounds;

/// Falling bodies that may touch one another within a step, and so fall in one world. Bodies of different clusters
/// cannot touch, so clusters step independently and in parallel.
pub(crate) struct RagdollCluster<'step, 'bodies> {
  pub(crate) ragdolls: Vec<&'step mut FallingRagdoll<'bodies>>,
  /// Box each body stays within over the step. They are not merged into one, which would also cover the space between
  /// them.
  bounds: Vec<StepBounds>,
}

impl<'step, 'bodies> RagdollCluster<'step, 'bodies> {
  /// Splits `ragdolls` into clusters for the next `step` seconds. The order of the clusters and of the bodies in each
  /// depends only on the order given.
  pub(crate) fn split(ragdolls: &'step mut [FallingRagdoll<'bodies>], step: f32) -> Vec<Self> {
    let mut clusters: Vec<Self> = Vec::new();

    for ragdoll in ragdolls {
      let bounds: StepBounds = StepBounds::of_ragdoll(ragdoll, step);
      let (met, apart): (Vec<Self>, Vec<Self>) = clusters.into_iter().partition(|cluster| cluster.meets(&bounds));

      clusters = apart;

      let mut joined: Self = Self {
        ragdolls: Vec::new(),
        bounds: Vec::new(),
      };

      for cluster in met {
        joined.ragdolls.extend(cluster.ragdolls);
        joined.bounds.extend(cluster.bounds);
      }

      joined.ragdolls.push(ragdoll);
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
