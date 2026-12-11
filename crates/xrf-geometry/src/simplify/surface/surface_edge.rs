/// An edge at a point, by the neighbour it leads to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SurfaceEdge {
  pub(crate) neighbour: u32,
  /// The point opposite the edge in the first of its faces.
  pub(crate) opposite: u32,
  /// Whether the surface ends at the edge: its faces, the two sides of a sheet included, share their opposite point.
  pub(crate) is_open: bool,
}

impl SurfaceEdge {
  /// Files in `edges` the ones each of `faces`, by the points at its corners, has at `point`, in the order first met.
  pub(crate) fn gather_into(edges: &mut Vec<Self>, faces: impl Iterator<Item = [u32; 3]>, point: u32) {
    edges.clear();

    for corners in faces {
      let Some([next, last]) = Self::get_others(corners, point) else {
        continue;
      };

      for (neighbour, opposite) in [(next, last), (last, next)] {
        match edges.iter_mut().find(|edge| edge.neighbour == neighbour) {
          Some(edge) => edge.is_open &= edge.opposite == opposite,
          None => edges.push(Self {
            neighbour,
            opposite,
            is_open: true,
          }),
        }
      }
    }
  }

  /// Whether the edge between `point` and `neighbour` is an open one of `faces`, by the points at their corners.
  pub(crate) fn is_open_among(faces: impl Iterator<Item = [u32; 3]>, point: u32, neighbour: u32) -> bool {
    let mut opposite = faces.filter_map(|corners| match Self::get_others(corners, point)? {
      [next, last] if next == neighbour => Some(last),
      [next, last] if last == neighbour => Some(next),
      _ => None,
    });

    opposite
      .next()
      .is_some_and(|first| opposite.all(|other| other == first))
  }

  /// The two of `corners` after `point` in winding order, or none for a face without it.
  pub(crate) fn get_others([a, b, c]: [u32; 3], point: u32) -> Option<[u32; 2]> {
    if a == point {
      Some([b, c])
    } else if b == point {
      Some([c, a])
    } else if c == point {
      Some([a, b])
    } else {
      None
    }
  }
}
