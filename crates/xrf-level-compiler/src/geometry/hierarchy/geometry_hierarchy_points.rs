use xrf_math::Vector3d;

/// Points that each hierarchy node's bounds are computed from.
///
/// A visual or tree holds its own points. A LOD or grown node refers to its leaves in order, as xrLC gathers its
/// children's points.
#[derive(Debug, Default)]
pub(crate) struct GeometryHierarchyPoints {
  /// Own points of each node, empty for a node over others.
  own: Vec<Vec<Vector3d>>,
  /// Leaves of each node, in order.
  leaves: Vec<Vec<usize>>,
}

impl GeometryHierarchyPoints {
  /// Adds the next node, a leaf with its own `points`.
  pub(crate) fn push_leaf(&mut self, points: Vec<Vector3d>) {
    self.leaves.push(vec![self.own.len()]);
    self.own.push(points);
  }

  /// Adds the next node, over the leaves of `children` in order.
  pub(crate) fn push_over(&mut self, children: impl IntoIterator<Item = usize>) {
    let leaves: Vec<usize> = children
      .into_iter()
      .flat_map(|child| self.leaves[child].iter().copied())
      .collect();

    self.own.push(Vec::new());
    self.leaves.push(leaves);
  }

  /// Iterates over the points of node `node`.
  pub(crate) fn get(&self, node: usize) -> impl Iterator<Item = &Vector3d> + Clone {
    self.leaves[node].iter().flat_map(|leaf| &self.own[*leaf])
  }
}
