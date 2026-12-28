use xray_level::{BuildCformFace, BuildCformFile, BuildCformRaycastFace, BuildPrjFile, BuildPrjMuModel};
use xrf_collections::hash_map::Entry;
use xrf_collections::{HashMap, HashSet};
use xrf_error::{XrfError, XrfResult};
use xrf_math::{Vector2d, Vector3d};

use crate::geometry::collision::geometry_collector::GeometryCollector;
use crate::geometry::mesh::geometry_mesh::GeometryMesh;
use crate::geometry::model::geometry_placement::GeometryPlacement;
use crate::geometry::surface::geometry_base_coordinates::GeometryBaseCoordinates;
use crate::geometry::surface::geometry_normals::GeometryNormals;
use crate::input::compiler_shaders::CompilerShaders;

/// Ray model the light, detail and AI compilers query, `build.cform`, as `CBuild::BuildRapid` builds it.
///
/// It holds the shadow-casting static faces in mesh order, then each multi-use reference's shadow-casting model faces,
/// placed by its transform (`export_cform_rcast`). Corners are packed over the scene's box, which is also the form's.
///
/// A face with the same corners as an earlier one is left out. Corners are compared after the smoothing split, so a
/// double-sided face keeps its back.
///
/// A face's record holds its material, game material and base coordinates, a static face's from
/// `GeometryBaseCoordinates`. Its handle, a face address in xrLC that no reader uses, is its index.
pub struct GeometryRayModel;

impl GeometryRayModel {
  /// Creates the ray model of `mesh`, split as `normals` with `coordinates`, and `project`'s multi-use references.
  ///
  /// # Errors
  ///
  /// Returns an error when `normals` or `coordinates` do not match `mesh`'s faces, a reference names a missing model, a
  /// placed model has no vertices or lacks a smoothing flag for each face, or a model face names a missing vertex or a
  /// material with no compiler shader.
  pub fn build(
    mesh: &GeometryMesh,
    normals: &GeometryNormals,
    coordinates: &GeometryBaseCoordinates,
    project: &BuildPrjFile,
    shaders: &CompilerShaders,
  ) -> XrfResult<BuildCformFile> {
    if normals.faces.len() != mesh.faces.len() || coordinates.faces.len() != mesh.faces.len() {
      return Err(XrfError::invalid(format!(
        "The smoothing split holds {} faces and the base coordinates {} of the mesh's {}",
        normals.faces.len(),
        coordinates.faces.len(),
        mesh.faces.len()
      )));
    }

    Self::collect(mesh, &normals.faces, &coordinates.faces, project, shaders, |model| {
      Ok(GeometryNormals::of(&GeometryMesh::of_model(model)?).faces)
    })
  }

  /// Creates the ray model `xrPhase_AdaptiveHT` uses for its sky term before the smoothing split (`BuildRapid(FALSE)`).
  ///
  /// It differs from [`Self::build`] in comparing repeats by the welded or loaded corners, which leaves out a
  /// double-sided face's back, and in keeping base coordinates as loaded.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::build`] for the references.
  pub fn build_welded(
    mesh: &GeometryMesh,
    project: &BuildPrjFile,
    shaders: &CompilerShaders,
  ) -> XrfResult<BuildCformFile> {
    let corners: Vec<[u32; 3]> = mesh.faces.iter().map(|face| face.vertices).collect();
    let coordinates: Vec<[Vector2d; 3]> = mesh.faces.iter().map(|face| face.texture_coordinates).collect();

    Self::collect(mesh, &corners, &coordinates, project, shaders, |model| {
      Ok(model.faces.iter().map(|face| face.vertices).collect())
    })
  }

  /// Returns the index of each of `mesh`'s faces in [`Self::build`]'s form, `None` for one left out.
  pub fn get_static_faces(
    mesh: &GeometryMesh,
    normals: &GeometryNormals,
    shaders: &CompilerShaders,
  ) -> Vec<Option<u32>> {
    Self::get_taken(mesh, &normals.faces, shaders)
  }

  /// Returns the index of each static face in the form, with repeats compared by `corners`; `None` for one left out.
  fn get_taken(mesh: &GeometryMesh, corners: &[[u32; 3]], shaders: &CompilerShaders) -> Vec<Option<u32>> {
    let mut count: u32 = 0;

    Self::get_unrepeated(mesh.faces.iter().zip(corners).map(|(face, corners)| {
      (
        corners,
        shaders.get(face.material).is_some_and(|shader| shader.casts_shadow()),
      )
    }))
    .into_iter()
    .map(|is_taken| {
      is_taken.then(|| {
        count += 1;
        count - 1
      })
    })
    .collect()
  }

  /// Returns whether each face of `model` is in the form, with repeats compared by `corners`
  /// (`xrMU_Model::export_cform_rcast`).
  ///
  /// Every placement of a model uses the same faces, as xrLC clears its marks for each.
  fn get_model_taken(model: &BuildPrjMuModel, corners: &[[u32; 3]], shaders: &CompilerShaders) -> XrfResult<Vec<bool>> {
    let casts_shadow: Vec<bool> = model
      .faces
      .iter()
      .enumerate()
      .map(|(number, face)| Ok(shaders.require(model, number, face)?.casts_shadow()))
      .collect::<XrfResult<_>>()?;

    Ok(Self::get_unrepeated(corners.iter().zip(casts_shadow)))
  }

  /// Returns whether each face casts a shadow and has corners no earlier taken face has, in any order (`FaceEqual`).
  fn get_unrepeated<'a>(faces: impl Iterator<Item = (&'a [u32; 3], bool)>) -> Vec<bool> {
    let mut taken: HashSet<[u32; 3]> = HashSet::new();

    faces
      .map(|(corners, casts_shadow)| casts_shadow && taken.insert(Self::get_key(corners)))
      .collect()
  }

  /// Creates the form of `mesh`'s faces and then the references', with repeats compared by `corners` and
  /// `model_corners`.
  fn collect(
    mesh: &GeometryMesh,
    corners: &[[u32; 3]],
    coordinates: &[[Vector2d; 3]],
    project: &BuildPrjFile,
    shaders: &CompilerShaders,
    model_corners: impl Fn(&BuildPrjMuModel) -> XrfResult<Vec<[u32; 3]>>,
  ) -> XrfResult<BuildCformFile> {
    let mut collector: GeometryCollector = GeometryCollector::new(&mesh.bounds);
    let mut faces: Vec<BuildCformFace> = Vec::new();
    let mut raycast_faces: Vec<BuildCformRaycastFace> = Vec::new();

    for ((face, taken), coordinates) in mesh
      .faces
      .iter()
      .zip(Self::get_taken(mesh, corners, shaders))
      .zip(coordinates)
    {
      if taken.is_some() {
        Self::push(
          &mut collector,
          &mut faces,
          &mut raycast_faces,
          &face.get_corners(&mesh.vertices),
          Self::get_record(face.material, face.game_material, *coordinates),
        );
      }
    }

    let mut model_taken: HashMap<u32, Vec<bool>> = HashMap::new();

    for (index, reference) in project.mu_references.iter().enumerate() {
      let model: &BuildPrjMuModel = GeometryPlacement::get_model(project, index, reference)?;
      let taken: &[bool] = match model_taken.entry(reference.model) {
        Entry::Occupied(entry) => entry.into_mut(),
        Entry::Vacant(entry) => entry.insert(Self::get_model_taken(model, &model_corners(model)?, shaders)?),
      };

      for (number, face) in model.faces.iter().enumerate() {
        if !taken[number] {
          continue;
        }

        Self::push(
          &mut collector,
          &mut faces,
          &mut raycast_faces,
          &GeometryPlacement::place(model, number, face, reference, &GeometryPlacement::RAY_MODEL_SUMS)?,
          Self::get_record(face.material, face.game_material, face.texture_coordinates),
        );
      }
    }

    Ok(BuildCformFile {
      version: BuildCformFile::CURRENT_VERSION,
      bounds: mesh.bounds,
      vertices: collector.into_vertices(),
      faces,
      raycast_faces,
    })
  }

  /// Returns a face's corners sorted, because `FaceEqual` accepts all six orders.
  fn get_key(corners: &[u32; 3]) -> [u32; 3] {
    let mut key: [u32; 3] = *corners;

    key.sort_unstable();
    key
  }

  /// Returns a face's record, `b_rc_face`, with its padding clear.
  fn get_record(material: u16, game_material: u32, texture_coordinates: [Vector2d; 3]) -> BuildCformRaycastFace {
    BuildCformRaycastFace {
      material,
      material_padding: 0,
      game_material,
      texture_coordinates,
      reserved: 0,
      trailing_padding: 0,
    }
  }

  /// Adds a face with its corners packed (`CollectorPacked::add_face_D`), and its record.
  fn push(
    collector: &mut GeometryCollector,
    faces: &mut Vec<BuildCformFace>,
    raycast_faces: &mut Vec<BuildCformRaycastFace>,
    corners: &[Vector3d; 3],
    record: BuildCformRaycastFace,
  ) {
    faces.push(BuildCformFace {
      vertices: corners.map(|corner| collector.pack(&corner)),
      face_handle: faces.len() as u32,
    });
    raycast_faces.push(record);
  }
}
