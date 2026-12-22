use std::cmp::Reverse;
use std::fmt;
use std::sync::Arc;

use oxijolt::{CompoundChild, DroppedTriangles, MeshSettings, Quat, Shape, Vec3};
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_gamemtl::{GameMtlFile, GameMtlMaterial};
use xrf_job::parallel::prelude::*;
use xrf_level::{LevelCformFace, LevelCformGeometry};
use xrf_math::{Aabb, Vector3d};

use crate::level::face_kind::FaceKind;

/// Level collision for a [`crate::PhysicsWorld`], one triangle mesh per game material. Each mesh carries its material
/// id, so contacts and rays report the surface material. Passable faces the character walks through but stands in,
/// such as water and bushes, are kept apart, for asking what the character is in; injurious passable faces apart again,
/// for rays alone. Its meshes build across the caller's pool, a large level in under half a second on 12 cores, so it
/// runs off the game loop.
pub struct PhysicsLevel {
  /// Shared with the worlds its solid faces stand in.
  pub(crate) shape: Arc<Shape>,
  /// Passable faces of non-injurious materials, which the character passes through; `None` when the level has none.
  pub(crate) passable_shape: Option<Shape>,
  /// Passable faces of injurious materials, which only rays see; `None` when the level has none.
  pub(crate) injurious_shape: Option<Shape>,
  /// Faces left out of the collision as passable, such as bushes.
  pub(crate) passable: usize,
  /// Faces the engine dropped as too small or thin.
  pub(crate) dropped: usize,
  /// The box around every vertex of the collision, `ObjectSpace.GetBoundingVolume`.
  pub(crate) bounds: Aabb,
}

impl PhysicsLevel {
  /// Builds the collision of `geometry` (a `level.cform`) with the game materials of `materials` (a `gamemtl.xr`).
  /// Passable faces are left out unless the material is an actor obstacle, as in X-Ray (`flPassable`,
  /// `flActorObstacle`); faces of unknown materials are kept. Those left out of non-injurious materials make the
  /// passable shape, as X-Ray's character takes such a material for its own (`foot_material_update`); those of
  /// injurious materials make the injurious shape, as X-Ray's bullets still cross every face (`firetrace_callback`).
  ///
  /// # Errors
  ///
  /// Returns an error when no face is left or the engine refuses a mesh.
  pub fn of_cform(geometry: &LevelCformGeometry, materials: &GameMtlFile) -> XrfResult<Self> {
    let kinds: Vec<FaceKind> = Self::find_kinds(materials);
    let mut by_material: BTreeMap<u16, Vec<&LevelCformFace>> = BTreeMap::new();

    for face in geometry.get_faces() {
      by_material.entry(face.material).or_default().push(face);
    }

    let meshes: Vec<MaterialMesh> = Self::build_meshes(geometry.get_vertices(), &by_material, &kinds)?;
    let has_kind = |kind: FaceKind| meshes.iter().any(|mesh| mesh.kind == kind);
    let kept: usize = meshes
      .iter()
      .filter(|mesh| mesh.kind == FaceKind::Solid)
      .map(|mesh| mesh.faces)
      .sum();
    let shape: Shape = Self::build_compound(&meshes, FaceKind::Solid)?;
    let passable_shape: Option<Shape> = has_kind(FaceKind::Passed)
      .then(|| Self::build_compound(&meshes, FaceKind::Passed))
      .transpose()?;
    let injurious_shape: Option<Shape> = has_kind(FaceKind::Injurious)
      .then(|| Self::build_compound(&meshes, FaceKind::Injurious))
      .transpose()?;

    Ok(Self {
      shape: Arc::new(shape),
      passable_shape,
      injurious_shape,
      passable: geometry.get_faces().len() - kept,
      dropped: meshes.iter().map(|mesh| mesh.dropped).sum(),
      bounds: Self::find_bounds(geometry.get_vertices()),
    })
  }

  /// The box around `vertices`, empty at the origin for none.
  fn find_bounds(vertices: &[Vector3d<f32>]) -> Aabb {
    Aabb::from_points(vertices).unwrap_or(Aabb {
      min: Vector3d::ZERO,
      max: Vector3d::ZERO,
    })
  }

  /// Returns how many faces were left out as passable.
  pub fn get_passable(&self) -> usize {
    self.passable
  }

  /// Returns how many faces the engine dropped as too small or thin.
  pub fn get_dropped(&self) -> usize {
    self.dropped
  }

  /// Builds a mesh of each material's faces in `by_material`, returned in the materials' order, each of the kind its
  /// material has in `kinds` ([`Self::find_kinds`]); an unknown material is solid.
  ///
  /// Each mesh is a task on the caller's pool, as Jolt builds each on the thread that asks for it, every kind in one
  /// list. The largest go first, since the last mesh to finish ends the build: a large level's largest material holds
  /// about a quarter of its faces.
  fn build_meshes(
    vertices: &[Vector3d<f32>],
    by_material: &BTreeMap<u16, Vec<&LevelCformFace>>,
    kinds: &[FaceKind],
  ) -> XrfResult<Vec<MaterialMesh>> {
    let mut largest_first: Vec<(&u16, &Vec<&LevelCformFace>)> = by_material.iter().collect();

    largest_first.sort_by_key(|(_, faces)| Reverse(faces.len()));

    let mut meshes: Vec<MaterialMesh> = largest_first
      .par_iter()
      .map_init(
        || vec![u32::MAX; vertices.len()],
        |remap, &(&material, faces)| {
          let (shape, lost): (Shape, DroppedTriangles) = Self::build_mesh(vertices, faces, remap).map_err(|error| {
            XrfError::internal(format!(
              "the level's collision of material {material} does not build: {error}"
            ))
          })?;

          Ok(MaterialMesh {
            material,
            kind: kinds.get(usize::from(material)).copied().unwrap_or(FaceKind::Solid),
            shape,
            faces: faces.len(),
            dropped: lost.indices().len(),
          })
        },
      )
      .collect::<XrfResult<Vec<MaterialMesh>>>()?;

    meshes.sort_by_key(|mesh| mesh.material);

    Ok(meshes)
  }

  /// Builds one compound of the `meshes` of `kind`, a child a material in the materials' order, each naming its
  /// material in its user data.
  fn build_compound(meshes: &[MaterialMesh], kind: FaceKind) -> XrfResult<Shape> {
    let children: Vec<CompoundChild<'_>> = meshes
      .iter()
      .filter(|mesh| mesh.kind == kind)
      .map(|mesh| CompoundChild {
        shape: &mesh.shape,
        position: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        user_data: u32::from(mesh.material),
      })
      .collect();

    Shape::new_compound(&children)
      .map_err(|error| XrfError::internal(format!("the level's collision does not build: {error}")))
  }

  /// Builds one material's mesh from `faces` with only the vertices they use. `remap` maps form vertices to mesh
  /// indices, `u32::MAX` when unset, and is reset before returning.
  fn build_mesh(
    vertices: &[Vector3d<f32>],
    faces: &[&LevelCformFace],
    remap: &mut [u32],
  ) -> Result<(Shape, DroppedTriangles), oxijolt::ShapeError> {
    let mut used: Vec<Vec3> = Vec::new();
    let mut taken: Vec<usize> = Vec::new();
    let mut take = |index: u32| -> u32 {
      let index: usize = index as usize;

      if remap[index] == u32::MAX {
        let vertex: Vector3d<f32> = vertices[index];

        remap[index] = u32::try_from(used.len()).unwrap_or(u32::MAX);
        used.push(Vec3::new(vertex.x, vertex.y, vertex.z));
        taken.push(index);
      }

      remap[index]
    };
    // X-Ray winds a face clockwise seen from its front in left-handed space, and Jolt counter-clockwise in
    // right-handed: the same order, whose edges' cross product points out of the front.
    let triangles: Vec<[u32; 3]> = faces
      .iter()
      .map(|face| {
        let [a, b, c] = face.vertices;

        [take(a), take(b), take(c)]
      })
      .collect();
    let built = Shape::new_mesh_with_settings(&used, &triangles, &MeshSettings::default());

    for index in taken {
      remap[index] = u32::MAX;
    }

    built
  }

  /// Returns what becomes of each material's faces, indexed by material id; an unknown material is solid.
  pub(crate) fn find_kinds(materials: &GameMtlFile) -> Vec<FaceKind> {
    let mut kinds: Vec<FaceKind> = vec![FaceKind::Solid; usize::from(u16::MAX) + 1];

    for material in &materials.materials {
      let kind: FaceKind = if !material.is_passable() || material.flags & GameMtlMaterial::FLAG_ACTOR_OBSTACLE != 0 {
        FaceKind::Solid
      } else if material.flags & GameMtlMaterial::FLAG_INJURIOUS == 0 {
        FaceKind::Passed
      } else {
        FaceKind::Injurious
      };

      if let Some(slot) = usize::try_from(material.id).ok().and_then(|id| kinds.get_mut(id)) {
        *slot = kind;
      }
    }

    kinds
  }
}

impl fmt::Debug for PhysicsLevel {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("PhysicsLevel")
      .field("passable", &self.passable)
      .field("dropped", &self.dropped)
      .finish_non_exhaustive()
  }
}

/// One material's mesh, built on a worker of its own.
struct MaterialMesh {
  material: u16,
  /// What the material's faces become.
  kind: FaceKind,
  shape: Shape,
  /// Faces of the material handed to the engine.
  faces: usize,
  /// Faces the engine dropped from it as too small or thin.
  dropped: usize,
}
