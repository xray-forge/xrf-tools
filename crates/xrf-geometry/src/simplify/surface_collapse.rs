use xrf_math::glam::Vec3;

use crate::mesh::mesh_vertex::MeshVertex;
use crate::simplify::level_tolerance::LevelTolerance;
use crate::simplify::surface::point_move::PointMove;
use crate::simplify::surface::simplified_surface::SimplifiedSurface;
use crate::simplify::surface::surface_edge::SurfaceEdge;
use crate::simplify::surface::surface_point::SurfacePoint;

/// A planned collapse: the faces left around the kept point, and the face that stands in for each lost vertex. One
/// value plans collapse after collapse, reusing its buffers.
#[derive(Default)]
pub(crate) struct SurfaceCollapse {
  points: PointMove,
  /// The edges at the lost point.
  edges: Vec<SurfaceEdge>,
  /// The faces between the two points, which the collapse removes.
  dropped: Vec<u32>,
  /// Vertices of the dropped faces at the two points.
  reached: Vec<ReachedVertex>,
  /// The faces around the kept point after the collapse, the first `moved` of them from around the lost point.
  faces: Vec<PlannedFace>,
  moved: usize,
  /// The vertices lost at the point, now or before, each with the face that stands in for it.
  stand_ins: Vec<StandIn>,
}

/// A dropped face's vertex at the lost point, and its vertex at the kept point.
#[derive(Clone, Copy)]
struct ReachedVertex {
  from: u16,
  onto: u16,
}

/// A face after the collapse.
#[derive(Clone, Copy)]
struct PlannedFace {
  face: u32,
  corners: [u16; 3],
}

/// A lost vertex and the face that stands in for it.
#[derive(Clone, Copy)]
struct StandIn {
  vertex: u16,
  face: u32,
}

impl SurfaceCollapse {
  /// Cosine of the widest angle a face may turn by in one collapse.
  const WIDEST_TURN: f32 = 0.25;

  /// Plans moving the lost one of `points` onto the kept one. Returns whether the surface allows it and every vertex
  /// lost around them stays within `tolerance`.
  pub(crate) fn plan(
    &mut self,
    surface: &SimplifiedSurface<'_>,
    points: PointMove,
    tolerance: &LevelTolerance,
  ) -> bool {
    self.points = points;

    surface.gather_edges_into(&mut self.edges, points.lost);

    self.is_sound(surface)
      && self.plan_faces(surface)
      && self.plan_stand_ins(surface, tolerance)
      && self.is_rim_kept(surface, tolerance)
  }

  /// Applies the planned collapse to `surface`, the one it was planned over.
  pub(crate) fn apply(&self, surface: &mut SimplifiedSurface<'_>) {
    for face in &self.dropped {
      surface.remove_face(*face);
    }

    for PlannedFace { face, corners } in &self.faces[..self.moved] {
      surface.move_face(*face, *corners, self.points.kept);
    }

    for StandIn { vertex, face } in &self.stand_ins {
      surface.file_lost(*face, *vertex);
    }

    surface.clear_point(self.points.lost);
  }

  /// Returns whether the surface keeps its topology: a point on an open edge moves only along it, and no fold lands on
  /// another and no hole closes, as each neighbour the two points share belongs to a face between them (Dey et al.,
  /// "Topology Preserving Edge Contraction", 1999).
  fn is_sound(&self, surface: &SimplifiedSurface<'_>) -> bool {
    let Some(along) = self.edges.iter().find(|edge| edge.neighbour == self.points.kept) else {
      return false;
    };
    let open: usize = self.edges.iter().filter(|edge| edge.is_open).count();
    let is_between = |neighbour: u32| {
      surface.get_faces_around(self.points.lost).iter().any(|face| {
        let corners: [u32; 3] = surface.get_points(*face);

        corners.contains(&self.points.kept) && corners.contains(&neighbour)
      })
    };

    (open == 0 || open == 2 && along.is_open)
      && surface
        .get_faces_around(self.points.kept)
        .iter()
        .filter_map(|face| SurfaceEdge::get_others(surface.get_points(*face), self.points.kept))
        .flatten()
        .filter(|neighbour| self.edges.iter().any(|edge| edge.neighbour == *neighbour))
        .all(is_between)
  }

  /// Plans the faces around the kept point. Returns whether each moved face finds its vertex there, still covers an
  /// area and does not turn over.
  fn plan_faces(&mut self, surface: &SimplifiedSurface<'_>) -> bool {
    self.dropped.clear();
    self.reached.clear();
    self.faces.clear();

    for face in surface.get_faces_around(self.points.lost) {
      if let (Some(from), Some(onto)) = (
        surface.find_corner_at(*face, self.points.lost),
        surface.find_corner_at(*face, self.points.kept),
      ) {
        self.dropped.push(*face);
        self.reached.push(ReachedVertex { from, onto });
      }
    }

    for face in surface.get_faces_around(self.points.lost) {
      if self.dropped.contains(face) {
        continue;
      }

      let Some(corners) = self.move_corners(surface, surface.get_corners(*face)) else {
        return false;
      };

      self.faces.push(PlannedFace { face: *face, corners });
    }

    self.moved = self.faces.len();

    for face in surface.get_faces_around(self.points.kept) {
      if !self.dropped.contains(face) {
        self.faces.push(PlannedFace {
          face: *face,
          corners: surface.get_corners(*face),
        });
      }
    }

    true
  }

  /// Moves the one of `corners` at the lost point to a vertex at the kept one: the vertex its own faces reach, or
  /// [`Self::find_across_crease`] where a crease separates it from those.
  ///
  /// Returns `None` where there is no such vertex, or where the face loses its area or turns past
  /// [`Self::WIDEST_TURN`].
  fn move_corners(&self, surface: &SimplifiedSurface<'_>, corners: [u16; 3]) -> Option<[u16; 3]> {
    let from: u16 = corners
      .into_iter()
      .find(|vertex| surface.get_point(*vertex) == self.points.lost)?;
    let onto: u16 = self
      .reached
      .iter()
      .find(|reached| reached.from == from)
      .map(|reached| reached.onto)
      .or_else(|| self.find_across_crease(surface, from))?;
    let moved: [u16; 3] = corners.map(|vertex| if vertex == from { onto } else { vertex });
    let normal = |corners: [u16; 3]| -> Vec3 {
      let [a, b, c]: [Vec3; 3] = corners.map(|vertex| surface.get_position(surface.get_point(vertex)));

      (b - a).cross(c - a)
    };
    let (before, after): (Vec3, Vec3) = (normal(corners), normal(moved));

    (after != Vec3::ZERO && before.dot(after) >= before.length() * after.length() * Self::WIDEST_TURN).then_some(moved)
  }

  /// Finds the vertex at the kept point that the texture continues to from `from` across a crease, the one with the
  /// nearest normal of several.
  fn find_across_crease(&self, surface: &SimplifiedSurface<'_>, from: u16) -> Option<u16> {
    let vertex: &MeshVertex = surface.get_vertex(from);
    let normal: Vec3 = Vec3::from(vertex.normal);
    let mut best: Option<(f32, u16)> = None;

    for reached in &self.reached {
      if !Self::is_one_texture(surface.get_vertex(reached.from), vertex) {
        continue;
      }

      for face in surface.get_faces_around(self.points.kept) {
        let Some(onto) = surface.find_corner_at(*face, self.points.kept) else {
          continue;
        };

        if !Self::is_one_texture(surface.get_vertex(onto), surface.get_vertex(reached.onto)) {
          continue;
        }

        let likeness: f32 = normal.dot(Vec3::from(surface.get_vertex(onto).normal));

        if best.is_none_or(|(most, _)| likeness > most) {
          best = Some((likeness, onto));
        }
      }
    }

    best.map(|(_, onto)| onto)
  }

  /// Returns whether the texture continues between two vertices at one point: equal coordinates and bones, and neither
  /// mirrored against the other. Only the normals, and the tangents turned by them, may differ.
  fn is_one_texture(first: &MeshVertex, second: &MeshVertex) -> bool {
    first.texture_coordinate == second.texture_coordinate
      && first.bones == second.bones
      && first.tangent.dot(&second.tangent) >= 0.0
      && first.binormal.dot(&second.binormal) >= 0.0
  }

  /// Finds the planned face nearest in deviation to each vertex lost around the lost point. Returns whether each has
  /// one within `tolerance`.
  fn plan_stand_ins(&mut self, surface: &SimplifiedSurface<'_>, tolerance: &LevelTolerance) -> bool {
    self.stand_ins.clear();

    for (index, face) in surface.get_faces_around(self.points.lost).iter().enumerate() {
      let own: Option<u16> = surface.find_corner_at(*face, self.points.lost).filter(|vertex| {
        surface.get_faces_around(self.points.lost)[..index]
          .iter()
          .all(|before| !surface.get_corners(*before).contains(vertex))
      });

      for vertex in own.into_iter().chain(surface.list_lost(*face)) {
        let Some(face) = self.find_stand_in(surface, vertex, tolerance) else {
          return false;
        };

        self.stand_ins.push(StandIn { vertex, face });
      }
    }

    true
  }

  /// Finds the planned face the lost `vertex` deviates least from, or `None` where all exceed `tolerance`.
  fn find_stand_in(&self, surface: &SimplifiedSurface<'_>, vertex: u16, tolerance: &LevelTolerance) -> Option<u32> {
    let lost: &MeshVertex = surface.get_vertex(vertex);
    let place: Vec3 = Vec3::from(lost.position);
    let texture_scale: f32 = surface.get_texture_scale(vertex);
    let mut least: f32 = 1.0;
    let mut best: Option<u32> = None;

    for PlannedFace { face, corners } in &self.faces {
      let corners: [&MeshVertex; 3] = corners.map(|corner| surface.get_vertex(corner));
      let nearest: SurfacePoint = SurfacePoint::nearest(corners.map(|corner| Vec3::from(corner.position)), place);

      // A sliver too thin to divide by has no finite nearest point.
      if !nearest.position.is_finite() || nearest.position.distance(place) > least * tolerance.distance {
        continue;
      }

      let deviation: f32 = nearest.get_deviation(corners, lost, texture_scale, tolerance);

      if deviation < least || best.is_none() && deviation <= least {
        least = deviation;
        best = Some(*face);
      }
    }

    best
  }

  /// Returns whether each vertex lost from an open edge stays within `tolerance` of an open edge left around the kept
  /// point.
  fn is_rim_kept(&self, surface: &SimplifiedSurface<'_>, tolerance: &LevelTolerance) -> bool {
    if !self.edges.iter().any(|edge| edge.is_open) {
      return true;
    }

    self
      .stand_ins
      .iter()
      .map(|stand_in| stand_in.vertex)
      .filter(|vertex| surface.is_rim(surface.get_point(*vertex)))
      .all(|vertex| {
        let place: Vec3 = Vec3::from(surface.get_vertex(vertex).position);

        self.is_near_rim(surface, place, tolerance.distance)
      })
  }

  /// Returns whether an open edge of the planned faces passes within `distance` of `place`.
  fn is_near_rim(&self, surface: &SimplifiedSurface<'_>, place: Vec3, distance: f32) -> bool {
    let planned = || {
      self
        .faces
        .iter()
        .map(|planned| planned.corners.map(|vertex| surface.get_point(vertex)))
    };
    let is_near = |from: u32, to: u32| {
      let [from, to]: [Vec3; 2] = [from, to].map(|point| surface.get_position(point));
      let along: Vec3 = to - from;
      let share: f32 = ((place - from).dot(along) / along.length_squared()).clamp(0.0, 1.0);

      (from + along * share).distance(place) <= distance
    };

    planned().any(|points| {
      let Some([next, last]) = SurfaceEdge::get_others(points, self.points.kept) else {
        return false;
      };

      [next, last].into_iter().any(|neighbour| {
        SurfaceEdge::is_open_among(planned(), self.points.kept, neighbour) && is_near(self.points.kept, neighbour)
      }) || surface.is_open_edge(next, last) && is_near(next, last)
    })
  }
}
