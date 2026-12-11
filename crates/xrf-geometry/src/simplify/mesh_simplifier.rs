use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

use xrf_math::glam::Vec3;

use crate::mesh::mesh::Mesh;
use crate::mesh::mesh_vertex::MeshVertex;
use crate::simplify::level_tolerance::LevelTolerance;
use crate::simplify::plane_quadric::PlaneQuadric;
use crate::simplify::surface::point_move::PointMove;
use crate::simplify::surface::simplified_surface::SimplifiedSurface;
use crate::simplify::surface::surface_edge::SurfaceEdge;
use crate::simplify::surface_collapse::SurfaceCollapse;

/// A mesh losing vertices edge by edge, coarser with every tolerance it is simplified to.
///
/// A collapse moves a point, every vertex standing at one position, onto a neighbour: each vertex onto the one its own
/// faces reach there, so texture seams, creases and the two sides of a sheet collapse along themselves and never
/// across. Collapses go cheapest first by [`PlaneQuadric`], and one is made only where every vertex the mesh has lost
/// around it stays within the tolerance of the surface left ([`SurfaceCollapse::plan`]), so a level's error is held to
/// the whole mesh rather than to the level before.
///
/// An open edge keeps its line, and where another child goes on from one, its every vertex: the two would otherwise
/// part between them.
pub(crate) struct MeshSimplifier<'a> {
  surface: SimplifiedSurface<'a>,
  /// Whether each point stays, as another child goes on from the open edge it stands on.
  is_pinned: Vec<bool>,
  /// What moving each point costs, by the planes of every point it took in.
  quadrics: Vec<PlaneQuadric>,
  /// Raised whenever a point takes another in or is lost, which makes the collapses weighed before stale.
  versions: Vec<u32>,
  queue: BinaryHeap<Reverse<Candidate>>,
  /// The collapses the last tolerance refused, tried again at the next.
  deferred: Vec<Candidate>,
  /// The edges and the collapse last looked at, kept for their buffers.
  edges: Vec<SurfaceEdge>,
  collapse: SurfaceCollapse,
}

/// A collapse weighed: its error, the points it moves and the version each had.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Candidate {
  error: f64,
  points: PointMove,
  versions: [u32; 2],
}

impl Eq for Candidate {}

impl Ord for Candidate {
  /// Cheapest first, then by points, so one mesh always simplifies alike.
  fn cmp(&self, other: &Self) -> Ordering {
    self
      .error
      .total_cmp(&other.error)
      .then_with(|| self.points.cmp(&other.points))
      .then_with(|| self.versions.cmp(&other.versions))
  }
}

impl PartialOrd for Candidate {
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    Some(self.cmp(other))
  }
}

impl<'a> MeshSimplifier<'a> {
  /// How much more an open edge's line weighs than a face's plane of the same size.
  const OPEN_EDGE_WEIGHT: f32 = 10.0;

  /// The weight of a collapse's length beside its planes' error, which orders the collapses over a flat surface.
  const LENGTH_WEIGHT: f64 = 1e-3;

  /// The whole of `mesh`, where `is_shared` finds the vertices another child has one at the place of.
  pub(crate) fn new(mesh: &'a Mesh<u16>, is_shared: impl Fn(&MeshVertex) -> bool) -> Self {
    let surface: SimplifiedSurface<'a> = SimplifiedSurface::of(mesh);
    let points: usize = surface.get_points_count();
    let mut is_pinned: Vec<bool> = vec![false; points];

    for (vertex, index) in mesh.vertices.iter().zip(0..) {
      let point: u32 = surface.get_point(index);

      is_pinned[point as usize] |= surface.is_rim(point) && is_shared(vertex);
    }

    let mut simplifier: Self = Self {
      quadrics: Self::weigh_surface(&surface),
      surface,
      is_pinned,
      versions: vec![0; points],
      queue: BinaryHeap::new(),
      deferred: Vec::new(),
      edges: Vec::new(),
      collapse: SurfaceCollapse::default(),
    };

    for point in 0..points as u32 {
      simplifier.surface.gather_edges_into(&mut simplifier.edges, point);

      for index in 0..simplifier.edges.len() {
        simplifier.weigh_collapse(PointMove {
          lost: point,
          kept: simplifier.edges[index].neighbour,
        });
      }
    }

    simplifier
  }

  /// Makes every collapse `tolerance` allows.
  pub(crate) fn simplify(&mut self, tolerance: &LevelTolerance) {
    self.queue.extend(self.deferred.drain(..).map(Reverse));

    while let Some(Reverse(candidate)) = self.queue.pop() {
      if self.get_versions(candidate.points) != candidate.versions {
        continue;
      }

      if self.collapse.plan(&self.surface, candidate.points, tolerance) {
        self.collapse.apply(&mut self.surface);
        self.follow_collapse(candidate.points);
      } else {
        self.deferred.push(candidate);
      }
    }
  }

  /// The faces left, over the mesh's own vertices.
  pub(crate) fn list_faces(&self) -> Vec<[u16; 3]> {
    self.surface.list_faces().collect()
  }

  /// Each point's planes: those of its faces, and at an open edge one standing on it square to its face.
  fn weigh_surface(surface: &SimplifiedSurface<'_>) -> Vec<PlaneQuadric> {
    let mut quadrics: Vec<PlaneQuadric> = vec![PlaneQuadric::default(); surface.get_points_count()];
    let mut edges: Vec<SurfaceEdge> = Vec::new();

    for face in surface.list_faces() {
      let points: [u32; 3] = face.map(|vertex| surface.get_point(vertex));
      let [a, b, c]: [Vec3; 3] = points.map(|point| surface.get_position(point));
      let cross: Vec3 = (b - a).cross(c - a);
      let plane: PlaneQuadric = PlaneQuadric::of_plane(a, cross.normalize_or_zero(), cross.length() * 0.5);

      for point in points {
        quadrics[point as usize] += plane;
      }
    }

    for (quadric, point) in quadrics.iter_mut().zip(0..) {
      if !surface.is_rim(point) {
        continue;
      }

      surface.gather_edges_into(&mut edges, point);

      for edge in edges.iter().filter(|edge| edge.is_open) {
        let [a, b, c]: [Vec3; 3] = [point, edge.neighbour, edge.opposite].map(|it| surface.get_position(it));
        let normal: Vec3 = (b - a).cross((b - a).cross(c - a)).normalize_or_zero();

        *quadric += PlaneQuadric::of_plane(a, normal, (b - a).length_squared() * Self::OPEN_EDGE_WEIGHT);
      }
    }

    quadrics
  }

  /// Gives the point kept the planes of the one now moved onto it, and weighs the collapses along its edges anew.
  fn follow_collapse(&mut self, PointMove { lost, kept }: PointMove) {
    let planes: PlaneQuadric = self.quadrics[lost as usize];

    self.quadrics[kept as usize] += planes;
    self.versions[lost as usize] += 1;
    self.versions[kept as usize] += 1;
    self.surface.gather_edges_into(&mut self.edges, kept);

    for index in 0..self.edges.len() {
      let neighbour: u32 = self.edges[index].neighbour;

      self.weigh_collapse(PointMove {
        lost: kept,
        kept: neighbour,
      });
      self.weigh_collapse(PointMove { lost: neighbour, kept });
    }
  }

  /// Files the collapse that moves `points`, unless the one it would lose stays.
  fn weigh_collapse(&mut self, points: PointMove) {
    let PointMove { lost, kept } = points;

    if self.is_pinned[lost as usize] {
      return;
    }

    let planes: PlaneQuadric = self.quadrics[lost as usize] + self.quadrics[kept as usize];
    let [from, onto]: [Vec3; 2] = [lost, kept].map(|point| self.surface.get_position(point));

    self.queue.push(Reverse(Candidate {
      error: planes.get_error(onto) + planes.weight * f64::from(from.distance_squared(onto)) * Self::LENGTH_WEIGHT,
      points,
      versions: self.get_versions(points),
    }));
  }

  /// The version of the point lost, and of the one kept.
  fn get_versions(&self, PointMove { lost, kept }: PointMove) -> [u32; 2] {
    [self.versions[lost as usize], self.versions[kept as usize]]
  }
}
