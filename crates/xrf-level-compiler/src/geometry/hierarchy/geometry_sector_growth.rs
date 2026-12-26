use xrf_math::{Aabb, EPS_L, Vector3d};

/// One sector's hierarchy while it grows (`CSector::BuildHierrarhy`).
///
/// Nodes are numbered within the sector, the given ones first and then each grown one, so sectors can grow in parallel.
/// Only boxes are kept: a grown node's box is its children's joined, which is also the box of all their points.
#[derive(Debug)]
pub(crate) struct GeometrySectorGrowth {
  boxes: Vec<Aabb>,
  /// Whether each node already has a parent.
  is_taken: Vec<bool>,
  /// Children of each grown node, by number, in the order it took them.
  grown: Vec<Vec<usize>>,
}

impl GeometrySectorGrowth {
  /// First size limit of a hierarchy node in metres, `c_SS_maxsize / 4`.
  const FIRST_SIZE: f32 = 8.0;

  /// Grows the hierarchy over nodes of `boxes` in a scene `widest` metres across; a node in `is_taken` is already under
  /// a LOD.
  pub(crate) fn grow(boxes: Vec<Aabb>, is_taken: Vec<bool>, widest: f32) -> Self {
    let mut growth: Self = Self {
      boxes,
      is_taken,
      grown: Vec::new(),
    };
    let mut limit: f32 = Self::FIRST_SIZE;
    let mut last: f32 = widest * 2.0;

    if last <= limit {
      last *= 2.0;
    }

    while limit <= last {
      growth.grow_within(limit);
      limit *= 2.0;
    }

    growth
  }

  /// Runs one pass: each free node in turn takes in free nodes while the joined box stays within `limit`, the one
  /// giving the smallest box first.
  ///
  /// Nodes grown in a pass wait for the next.
  fn grow_within(&mut self, limit: f32) {
    let count: usize = self.boxes.len();
    let mut near: Vec<usize> = Vec::new();

    for start in 0..count {
      if self.is_taken[start] {
        continue;
      }

      let mut children: Vec<usize> = vec![start];
      let mut bounds: Aabb = self.boxes[start];

      // Earlier free nodes are skipped: each already failed to join any node that is still free.
      near.clear();
      near.extend((start + 1..count).filter(|node| !self.is_taken[*node]));

      while let Some(chosen) = self.take_nearest(&mut near, &bounds, limit) {
        children.push(chosen);
        self.is_taken[chosen] = true;
        bounds = bounds.merge(&self.boxes[chosen]);
      }

      if children.len() > 1 {
        self.is_taken[start] = true;
        self.boxes.push(bounds);
        self.is_taken.push(false);
        self.grown.push(children);
      }
    }
  }

  /// Removes from `near` and returns the node whose box joined with `bounds` has the least volume, the first of equals.
  ///
  /// Nodes whose joined box exceeds `limit` are dropped, because they would not fit a larger box either.
  fn take_nearest(&self, near: &mut Vec<usize>, bounds: &Aabb, limit: f32) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;

    near.retain(|node| {
      let merged: Aabb = bounds.merge(&self.boxes[*node]);
      let side: Vector3d = &merged.max - &merged.min;

      if [side.x, side.y, side.z].iter().any(|value| value + EPS_L > limit) {
        return false;
      }

      let volume: f32 = side.x * side.y * side.z;

      if best.is_none_or(|(_, smallest)| volume < smallest) {
        best = Some((*node, volume));
      }

      true
    });

    let (chosen, _) = best?;

    near.retain(|node| *node != chosen);
    Some(chosen)
  }

  /// Returns the sector's root: the last node grown, else the first free one, or `None` for a sector with no node.
  pub(crate) fn get_root(&self) -> Option<usize> {
    if self.grown.is_empty() {
      self.is_taken.iter().position(|is_taken| !is_taken)
    } else {
      Some(self.boxes.len() - 1)
    }
  }

  /// Returns the children of each grown node, by number, in the order it took them.
  pub(crate) fn get_grown(&self) -> &[Vec<usize>] {
    &self.grown
  }
}
