use xray_editable_level::{EditableSceneObject, EditableWallmarkTool};
use xray_editable_object::{EditableMesh, EditableObjectFile};
use xray_gamemtl::{GameMtlFile, GameMtlMaterial};
use xray_level::BuildPrjFace;
use xrf_error::{XrfError, XrfResult};
use xrf_geometry::FaceArea;
use xrf_math::{Matrix4x4, Vector2d, Vector3d};

use crate::build::level_build_sectors::LevelBuildSectors;
use crate::build::level_build_surfaces::LevelBuildSurfaces;
use crate::build::level_build_tables::LevelBuildTables;
use crate::parts::level_occluder_conversion::LevelOccluderConversion;

/// Static geometry for xrLC in world space, with a smoothing group per face: the static objects
/// (`SceneBuilder::BuildMesh`) and the wall marks (`ESceneWallmarkTool::ExportStatic`).
#[derive(Default)]
pub(crate) struct LevelBuildGeometry {
  pub(crate) vertices: Vec<Vector3d>,
  pub(crate) faces: Vec<BuildPrjFace>,
  pub(crate) smoothing_groups: Vec<u32>,
  /// Faces of occluder, breakable and climbable surfaces, which other files take.
  pub(crate) skipped_faces: usize,
  /// Faces of no area left out, wall marks' included.
  pub(crate) invalid_faces: usize,
}

impl LevelBuildGeometry {
  /// Compiler shader of the wall marks' faces, the wall mark tool's `COMPILER_SHADER`.
  const WALLMARK_COMPILER_SHADER: &'static str = "def_shaders\\def_vertex_ghost_no_shadow";

  /// `D3DFVF_TEXCOUNT_MASK`: the bits of a surface's FVF counting its texture coordinate sets.
  const TEXTURE_COUNT_MASK: u32 = 0xF00;
  /// Shift of [`Self::TEXTURE_COUNT_MASK`].
  const TEXTURE_COUNT_SHIFT: u32 = 8;

  /// Adds the faces of `object`, placed by `placed`, each mesh in the sector naming it.
  ///
  /// # Errors
  ///
  /// Returns an error, as the Build stops, for a surface the object lacks, that names no texture, of a missing or
  /// dynamic game material, or without exactly one texture coordinate set, and for a face naming points or maps its
  /// mesh lacks.
  pub(crate) fn add_object(
    &mut self,
    placed: &EditableSceneObject,
    object: &EditableObjectFile,
    sectors: &LevelBuildSectors,
    tables: &mut LevelBuildTables,
    game_materials: &GameMtlFile,
  ) -> XrfResult {
    self.add_meshes(
      placed,
      object,
      &placed.object.transform.to_matrix(),
      |mesh| sectors.find(&placed.object.name, &mesh.name),
      tables,
      game_materials,
    )
  }

  /// Adds `object` as a multi-use model in its own space (`BuildMUObject`), every face in the sector of `placed`, its
  /// first placement, and returns that sector.
  ///
  /// # Errors
  ///
  /// Returns an error where [`Self::add_object`] does.
  pub(crate) fn add_model(
    &mut self,
    placed: &EditableSceneObject,
    object: &EditableObjectFile,
    sectors: &LevelBuildSectors,
    tables: &mut LevelBuildTables,
    game_materials: &GameMtlFile,
  ) -> XrfResult<u16> {
    let sector: u16 = Self::get_model_sector(placed, object, sectors);

    self.add_meshes(placed, object, &Matrix4x4::IDENTITY, |_| sector, tables, game_materials)?;

    Ok(sector)
  }

  /// Returns the sector naming the first mesh of a multi-use placement (`PortalUtils.FindSector`), else the default
  /// one.
  pub(crate) fn get_model_sector(
    placed: &EditableSceneObject,
    object: &EditableObjectFile,
    sectors: &LevelBuildSectors,
  ) -> u16 {
    let first: &str = object
      .meshes
      .iter()
      .flatten()
      .next()
      .map(|mesh| mesh.name.as_str())
      .unwrap_or_default();

    sectors.find(&placed.object.name, first)
  }

  /// Adds the faces of `object` placed by `matrix`, each mesh in the sector `sector_of` returns for it.
  fn add_meshes(
    &mut self,
    placed: &EditableSceneObject,
    object: &EditableObjectFile,
    matrix: &Matrix4x4,
    sector_of: impl Fn(&EditableMesh) -> u16,
    tables: &mut LevelBuildTables,
    game_materials: &GameMtlFile,
  ) -> XrfResult {
    let surfaces: LevelBuildSurfaces<'_> = LevelBuildSurfaces::of(placed, object);

    for mesh in object.meshes.iter().flatten() {
      let sector: u16 = sector_of(mesh);
      let offset: u32 = u32::try_from(self.vertices.len())
        .map_err(|_| XrfError::invalid("A build holds more vertices than its u32 indices number"))?;
      let uvs: Vec<[Vector2d; 3]> = mesh.get_first_texture_coordinates()?;

      self
        .vertices
        .extend(mesh.points.iter().map(|point| matrix.transform_point(point)));

      for (surface, surface_faces) in surfaces.get_groups(mesh)? {
        // Its faces go to `level.hom` instead.
        if surface.game_material == LevelOccluderConversion::OCCLUDER_GAME_MATERIAL {
          self.skipped_faces += surface_faces.faces.len();
          continue;
        }

        // As `BuildMesh` does, registered before the game material is checked, so the tables hold the material of a
        // breakable or climbable surface too.
        let material: u16 = tables.get_material(
          &surface.shader,
          Some(&surface.compiler_shader),
          &surface.texture,
          sector,
        )?;
        let game_material: &GameMtlMaterial = game_materials
          .find_material_by_name(&surface.game_material)
          .ok_or_else(|| {
            XrfError::invalid(format!(
              "Surface '{}' of '{}' contains undefined game material '{}'",
              surface.name, placed.reference, surface.game_material
            ))
          })?;

        if game_material.flags & (GameMtlMaterial::FLAG_BREAKABLE | GameMtlMaterial::FLAG_CLIMABLE) != 0 {
          self.skipped_faces += surface_faces.faces.len();
          continue;
        }

        if game_material.flags & GameMtlMaterial::FLAG_DYNAMIC != 0 {
          return Err(XrfError::invalid(format!(
            "Surface '{}' of '{}' contains non-static game material '{}'",
            surface.name, placed.reference, surface.game_material
          )));
        }

        if (surface.fvf & Self::TEXTURE_COUNT_MASK) >> Self::TEXTURE_COUNT_SHIFT != 1 {
          return Err(XrfError::invalid(format!(
            "Surface '{}' of '{}' contains more than 1 texture refs",
            surface.name, placed.reference
          )));
        }

        for face in &surface_faces.faces {
          self.add_face(
            mesh,
            *face as usize,
            offset,
            &uvs,
            material,
            game_material.id,
            surface.is_two_sided(),
          )?;
        }
      }
    }

    Ok(())
  }

  /// Adds a face of `mesh`, and its back where `is_two_sided`; a face of no area is counted and left out.
  #[expect(
    clippy::too_many_arguments,
    reason = "the face's mesh, its place in the build and what dresses it"
  )]
  fn add_face(
    &mut self,
    mesh: &EditableMesh,
    face: usize,
    offset: u32,
    uvs: &[[Vector2d; 3]],
    material: u16,
    game_material: u32,
    is_two_sided: bool,
  ) -> XrfResult {
    let corners = &mesh
      .faces
      .get(face)
      .ok_or_else(|| XrfError::invalid(format!("Mesh '{}' names face {face}", mesh.name)))?
      .corners;
    let points: [u32; 3] = corners.each_ref().map(|corner| corner.point);

    if !FaceArea::is_enough(&points.map(|point| mesh.points[point as usize])) {
      self.invalid_faces += 1;
      return Ok(());
    }

    let smoothing: u32 = mesh
      .smoothing_groups
      .as_ref()
      .and_then(|groups| groups.get(face).copied())
      .unwrap_or(EditableMesh::FLAT_FACE_SMOOTHING);
    let uv: [Vector2d; 3] = uvs[face];

    self.faces.push(BuildPrjFace {
      vertices: points.map(|point| point + offset),
      texture_coordinates: uv,
      material,
      material_padding: 0,
      game_material,
    });
    self
      .smoothing_groups
      .push(smoothing & !EditableMesh::BACK_FACE_SMOOTHING_FLAG);

    if is_two_sided {
      self.faces.push(BuildPrjFace {
        vertices: [points[2], points[1], points[0]].map(|point| point + offset),
        texture_coordinates: [uv[2], uv[1], uv[0]],
        material,
        material_padding: 0,
        game_material,
      });
      self
        .smoothing_groups
        .push(smoothing | EditableMesh::BACK_FACE_SMOOTHING_FLAG);
    }

    Ok(())
  }

  /// Adds every wall mark's triangles, each mark in the sector its bounds lie in, with zero game material and
  /// smoothing.
  ///
  /// A triangle of no area is counted and left out, unlike in the editor: xrLC refuses it (`Face::Verify`) and stops
  /// the build on seven, as many as vanilla `jupiter` holds.
  ///
  /// # Errors
  ///
  /// Returns an error when a table outgrows its indices.
  pub(crate) fn add_wallmarks(
    &mut self,
    tool: &EditableWallmarkTool,
    sectors: &LevelBuildSectors,
    tables: &mut LevelBuildTables,
  ) -> XrfResult {
    for slot in &tool.slots {
      for mark in &slot.marks {
        let sector: u16 = sectors.calculate(&mark.bounds.center, mark.bounds.radius);
        let material: u16 = tables.get_material(
          &slot.shader,
          Some(Self::WALLMARK_COMPILER_SHADER),
          &slot.texture,
          sector,
        )?;

        for triangle in mark.vertices.as_chunks::<3>().0 {
          if !FaceArea::is_enough(&triangle.each_ref().map(|vertex| vertex.position)) {
            self.invalid_faces += 1;
            continue;
          }

          let first: u32 = u32::try_from(self.vertices.len())
            .map_err(|_| XrfError::invalid("A build holds more vertices than its u32 indices number"))?;

          self.vertices.extend(triangle.iter().map(|vertex| vertex.position));
          self.faces.push(BuildPrjFace {
            vertices: [first, first + 1, first + 2],
            texture_coordinates: [0, 1, 2].map(|corner| Vector2d::new(triangle[corner].u, triangle[corner].v)),
            material,
            material_padding: 0,
            game_material: 0,
          });
          self.smoothing_groups.push(0);
        }
      }
    }

    Ok(())
  }
}
