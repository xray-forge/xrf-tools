use xray_level::{LevelCformFace, LevelCformGeometry, LevelSurfaceMaterials};
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_geometry::{BvhTracer, Tracer, Triangle};
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;

use crate::geometry::level_collision_lookup::LevelCollisionLookup;

/// Render geometry found lying on a collision face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LevelCollisionCover {
  /// No render triangle found on it yet.
  None,
  /// A static render triangle.
  Static,
  /// Only a tree's triangle; the face comes back with the tree.
  Tree,
  /// Only a collision-only triangle of a placed library object; the face comes back with the object.
  Instance,
}

/// Index of a level's collision form (`level.cform`) that finds the face under each render triangle.
///
/// The faces left uncovered are collision-only geometry, built from surfaces that collide without rendering.
pub struct LevelCollisionIndex {
  geometry: LevelCformGeometry,
  /// Faces by their three exact points.
  exact: HashMap<[[u32; 3]; 3], Vec<u32>>,
  /// Faces of each sector, in form order.
  sector_faces: Vec<Vec<u32>>,
  tracer: BvhTracer,
  covers: Vec<LevelCollisionCover>,
  /// Material under each static render triangle found since the last [`Self::cover_under_static`], by its points in
  /// order.
  static_materials: HashMap<[[u32; 3]; 3], u16>,
}

impl LevelCollisionIndex {
  /// Material of a render triangle on no collision face; face materials are 14-bit ids below it.
  const NO_MATERIAL: u16 = u16::MAX;

  pub fn new(geometry: LevelCformGeometry) -> Self {
    let mut exact: HashMap<[[u32; 3]; 3], Vec<u32>> = HashMap::with_capacity(geometry.get_faces().len());
    let mut sector_faces: Vec<Vec<u32>> = Vec::new();

    for (face, index) in geometry.get_faces().iter().zip(0u32..) {
      exact
        .entry(Self::get_key(&geometry.get_triangle(face)))
        .or_default()
        .push(index);

      let sector: usize = usize::from(face.sector);

      if sector_faces.len() <= sector {
        sector_faces.resize_with(sector + 1, Vec::new);
      }

      sector_faces[sector].push(index);
    }

    Self {
      tracer: geometry.build_tracer(),
      covers: vec![LevelCollisionCover::None; geometry.get_faces().len()],
      geometry,
      exact,
      sector_faces,
      static_materials: HashMap::new(),
    }
  }

  /// Finds the collision face under a static render triangle and marks it covered.
  pub fn find_static(&mut self, points: &[Vector3d; 3]) -> LevelCollisionLookup {
    let lookup: LevelCollisionLookup = self.find(points, LevelCollisionCover::Static);

    self.static_materials.insert(
      Self::get_ordered_key(points),
      lookup.get_material().unwrap_or(Self::NO_MATERIAL),
    );

    lookup
  }

  /// Finds the collision face under a tree's triangle, given in level space, and marks it as the tree's unless already
  /// covered.
  pub fn find_tree(&mut self, points: &[Vector3d; 3]) -> LevelCollisionLookup {
    self.find(points, LevelCollisionCover::Tree)
  }

  /// Marks the collision face under a placed library object's collision-only triangle as the object's unless already
  /// covered.
  pub fn cover_instance(&mut self, points: &[Vector3d; 3]) {
    self.find(points, LevelCollisionCover::Instance);
  }

  /// Covers each uncovered face of `sector` that lies under one of `triangles`, the sector's static render triangles,
  /// when that triangle lies on the same game material.
  ///
  /// It catches the faces xrLC kept whole while splitting the render faces over them. A face of another material stays
  /// uncovered, such as a collision-only prop on a floor. The materials [`Self::find_static`] found are used and then
  /// dropped.
  ///
  /// # Errors
  ///
  /// Returns an error when there are more triangles than `u32` indices.
  pub fn cover_under_static(&mut self, sector: u16, triangles: &[[Vector3d; 3]]) -> XrfResult {
    let found: HashMap<[[u32; 3]; 3], u16> = std::mem::take(&mut self.static_materials);
    let uncovered: Vec<usize> = self
      .sector_faces
      .get(usize::from(sector))
      .map(Vec::as_slice)
      .unwrap_or_default()
      .iter()
      .map(|index| *index as usize)
      .filter(|index| self.covers[*index] == LevelCollisionCover::None)
      .collect();

    if uncovered.is_empty() || triangles.is_empty() {
      return Ok(());
    }

    u32::try_from(triangles.len())
      .map_err(|_| XrfError::invalid("A sector holds more render triangles than a tracer indexes"))?;

    // Material under each render triangle, `NO_MATERIAL` where it lies on no face.
    let materials: Vec<u16> = triangles
      .iter()
      .map(|points| match found.get(&Self::get_ordered_key(points)) {
        Some(material) => *material,
        None => self.locate(points).1.get_material().unwrap_or(Self::NO_MATERIAL),
      })
      .collect();
    let render: BvhTracer = BvhTracer::of_triangles(
      triangles
        .iter()
        .map(|points| Triangle::new(points.map(Vec3::from)))
        .collect(),
    );

    for index in uncovered {
      let face: &LevelCformFace = &self.geometry.get_faces()[index];
      let Some((centre, normal)) = Self::get_centre_and_normal(&self.geometry.get_triangle(face)) else {
        continue;
      };

      if render
        .get_face_nearest_along(
          Vec3::from(&centre),
          Vec3::from(&normal),
          LevelSurfaceMaterials::COLLISION_REACH,
        )
        .is_some_and(|triangle| materials[triangle as usize] == face.material)
      {
        self.covers[index] = LevelCollisionCover::Static;
      }
    }

    Ok(())
  }

  /// Returns the collision faces no render triangle lies on, with their indices in the form.
  pub fn get_uncovered(&self) -> impl Iterator<Item = (u32, &LevelCformFace)> {
    self.covered(LevelCollisionCover::None)
  }

  /// Counts the collision faces only a tree's triangles lie on.
  pub fn count_tree_covered(&self) -> usize {
    self.covered(LevelCollisionCover::Tree).count()
  }

  /// Counts the faces only a placed library object's collision-only triangles lie on.
  pub fn count_instance_covered(&self) -> usize {
    self.covered(LevelCollisionCover::Instance).count()
  }

  /// Counts the faces of the form.
  pub fn count_faces(&self) -> usize {
    self.covers.len()
  }

  /// Returns the corners of a face.
  pub fn get_triangle(&self, face: &LevelCformFace) -> [Vector3d; 3] {
    self.geometry.get_triangle(face)
  }

  fn covered(&self, cover: LevelCollisionCover) -> impl Iterator<Item = (u32, &LevelCformFace)> {
    self
      .geometry
      .get_faces()
      .iter()
      .zip(0u32..)
      .zip(&self.covers)
      .filter(move |(_, it)| **it == cover)
      .map(|((face, index), _)| (index, face))
  }

  /// Locates a triangle and marks the faces under it with `cover`.
  fn find(&mut self, points: &[Vector3d; 3], cover: LevelCollisionCover) -> LevelCollisionLookup {
    let (faces, lookup) = self.locate(points);

    for face in faces {
      Self::mark(&mut self.covers[face as usize], cover);
    }

    lookup
  }

  /// Finds the faces a triangle lies on: those of its exact points, else the nearest one its normal crosses from its
  /// centre, within [`LevelSurfaceMaterials::COLLISION_REACH`] either side.
  fn locate(&self, points: &[Vector3d; 3]) -> (Vec<u32>, LevelCollisionLookup) {
    if let Some(faces) = self.exact.get(&Self::get_key(points)) {
      return (
        faces.clone(),
        LevelCollisionLookup::Exact(self.geometry.get_faces()[faces[0] as usize].material),
      );
    }

    // A degenerate triangle has no normal to trace along.
    let Some((centre, normal)) = Self::get_centre_and_normal(points) else {
      return (Vec::new(), LevelCollisionLookup::None);
    };

    match self.tracer.get_face_nearest_along(
      Vec3::from(&centre),
      Vec3::from(&normal),
      LevelSurfaceMaterials::COLLISION_REACH,
    ) {
      Some(face) => (
        vec![face],
        LevelCollisionLookup::Traced(self.geometry.get_faces()[face as usize].material),
      ),
      None => (Vec::new(), LevelCollisionLookup::None),
    }
  }

  /// Returns a triangle's centre and unit normal, or `None` when it is degenerate.
  fn get_centre_and_normal([a, b, c]: &[Vector3d; 3]) -> Option<(Vector3d, Vector3d)> {
    let cross: Vector3d = (b - a).cross(&(c - a));
    let length: f32 = cross.length();

    length.is_normal().then(|| (&(&(a + b) + c) / 3.0, &cross / length))
  }

  /// Marks a face with `cover`; a static cover replaces any other, and any other only no cover.
  fn mark(current: &mut LevelCollisionCover, cover: LevelCollisionCover) {
    if *current == LevelCollisionCover::None || cover == LevelCollisionCover::Static {
      *current = cover;
    }
  }

  /// Returns the bits of a triangle's points, sorted so the starting corner and winding do not matter.
  fn get_key(points: &[Vector3d; 3]) -> [[u32; 3]; 3] {
    let mut key: [[u32; 3]; 3] = Self::get_ordered_key(points);

    key.sort_unstable();
    key
  }

  /// Returns the bits of a triangle's points in their own order, which keeps the winding [`Self::locate`] traces along.
  fn get_ordered_key(points: &[Vector3d; 3]) -> [[u32; 3]; 3] {
    points.map(|point| [point.x.to_bits(), point.y.to_bits(), point.z.to_bits()])
  }
}
