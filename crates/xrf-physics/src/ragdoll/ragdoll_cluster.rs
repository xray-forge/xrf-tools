use crate::ragdoll::falling_ragdoll::FallingRagdoll;
use crate::ragdoll::step_bounds::StepBounds;

/// Falling bodies that may touch one another within a step, which so fall in one world. Bodies of two clusters cannot,
/// so each falls alike whatever becomes of the other, and at the same time.
pub(crate) struct RagdollCluster<'step, 'bodies> {
  pub(crate) ragdolls: Vec<&'step mut FallingRagdoll<'bodies>>,
  /// The box each stays within over the step. Boxes stay apart where one round them all would take in what lies
  /// between.
  bounds: Vec<StepBounds>,
}

impl<'step, 'bodies> RagdollCluster<'step, 'bodies> {
  /// Splits `ragdolls` into the clusters they fall in over the next `step` seconds. Clusters and the bodies of each
  /// come in an order the given one alone decides.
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

  /// Whether one of its bodies may touch what stays within `bounds`.
  pub(crate) fn meets(&self, bounds: &StepBounds) -> bool {
    self.bounds.iter().any(|own| own.meets(bounds))
  }
}
