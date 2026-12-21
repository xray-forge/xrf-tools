use xrf_math::{Aabb, EPS_L, Vector3d};

/// One sector's hierarchy as it grows (`CSector::BuildHierrarhy`): its nodes numbered from zero, the ones it was given
/// first and then each one grown, so that sectors grow beside each other.
///
/// Only boxes are kept: a grown node's is its children's joined, which is also the box of all their points.
#[derive(Debug)]
pub(crate) struct GeometrySectorGrowth {
  boxes: Vec<Aabb>,
  /// Whether each node already has a parent.
  is_taken: Vec<bool>,
  /// Each grown node's children, by number, in the order it took them.
  grown: Vec<Vec<usize>>,
}

impl GeometrySectorGrowth {
  /// The smallest size a hierarchy node starts from, `c_SS_maxsize / 4`.
  const FIRST_SIZE: f32 = 8.0;

  /// The hierarchy over nodes of `boxes`, those `is_taken` already under a LOD, in a scene `widest` on its widest side.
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

  /// One pass: each free node in turn takes in free nodes while the joined box stays within `limit`, the one giving the
  /// smallest box first. The nodes a pass grows wait for the next.
  fn grow_within(&mut self, limit: f32) {
    let count: usize = self.boxes.len();
    let mut near: Vec<usize> = Vec::new();

    for start in 0..count {
      if self.is_taken[start] {
        continue;
      }

      let mut children: Vec<usize> = vec![start];
      let mut bounds: Aabb = self.boxes[start];

      // A free node before this one joined none that is still free, so no box over this one and it fits either.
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

  /// Takes from `near` the node giving the smallest box joined with `bounds`, by volume, the first of equals, and drops
  /// those whose joined box outgrows `limit`, as they would with any larger box.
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

  /// The sector's root: the last node grown, else its first free one, or none where it has no node.
  pub(crate) fn get_root(&self) -> Option<usize> {
    if self.grown.is_empty() {
      self.is_taken.iter().position(|is_taken| !is_taken)
    } else {
      Some(self.boxes.len() - 1)
    }
  }

  /// Each grown node's children, by number, in the order it took them.
  pub(crate) fn get_grown(&self) -> &[Vec<usize>] {
    &self.grown
  }
}
