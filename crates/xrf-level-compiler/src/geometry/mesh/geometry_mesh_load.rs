use xray_level::{BuildPrjFile, BuildPrjMaterial};
use xrf_error::{XrfError, XrfResult};
use xrf_math::Aabb;

use crate::geometry::mesh::geometry_face::GeometryFace;
use crate::geometry::mesh::geometry_mesh::GeometryMesh;
use crate::input::compiler_shaders::CompilerShaders;

impl GeometryMesh {
  /// Limit of the game material ids xrLC accepts, which `CBuild::Load` asserts.
  const GAME_MATERIAL_LIMIT: u32 = 1 << 16;

  /// Loads the static geometry of `project` as `CBuild::Load` does.
  ///
  /// Smoothing flags are required. Projects from Clear Sky's editor onwards have them; Shadow of Chernobyl's do not,
  /// and xrLC reads those only under `-nosmg`.
  ///
  /// # Errors
  ///
  /// Returns an error listing a few problems of each kind with their counts: a face that names a missing vertex or
  /// material, a game material over the limit, a material that names a missing texture or shader, or smoothing flags
  /// that are missing or not one a face.
  pub fn load(project: &BuildPrjFile) -> XrfResult<Self> {
    Self::check(project)?;

    let smoothing: &[u32] = project.smoothing_groups.as_deref().unwrap_or_default();
    let bounds: Aabb = Aabb::from_points(&project.vertices)
      .ok_or_else(|| XrfError::invalid("The project holds no static geometry to compile"))?;

    Ok(Self {
      vertices: project.vertices.clone(),
      faces: project
        .faces
        .iter()
        .zip(smoothing)
        .enumerate()
        .map(|(index, (face, smoothing))| GeometryFace {
          vertices: face.vertices,
          texture_coordinates: face.texture_coordinates,
          material: face.material,
          game_material: face.game_material,
          smoothing: *smoothing,
          source: index as u32,
        })
        .collect(),
      bounds,
    })
  }

  /// Checks `project` for every problem that would stop xrLC or make it read past a table.
  fn check(project: &BuildPrjFile) -> XrfResult {
    let mut findings: Vec<String> = Vec::new();
    let mut report = |kind: &str, found: Vec<String>| {
      if !found.is_empty() {
        let shown: Vec<String> = found.iter().take(5).cloned().collect();

        findings.push(format!("{} {kind}: {}", found.len(), shown.join("; ")));
      }
    };

    match &project.smoothing_groups {
      None => report(
        "faces without smoothing flags",
        vec![String::from("the project carries none")],
      ),
      Some(groups) if groups.len() != project.faces.len() => report(
        "smoothing flags not one a face",
        vec![format!("{} flags for {} faces", groups.len(), project.faces.len())],
      ),
      Some(_) => {}
    }

    let vertices: usize = project.vertices.len();
    let materials: &[BuildPrjMaterial] = &project.materials;

    report(
      "faces naming a vertex the project lacks",
      Self::find(&project.faces, |face| {
        face
          .vertices
          .iter()
          .find(|vertex| **vertex as usize >= vertices)
          .map(|vertex| format!("vertex {vertex} of {vertices}"))
      }),
    );
    report(
      "faces naming a material the project lacks",
      Self::find(&project.faces, |face| {
        (usize::from(face.material) >= materials.len())
          .then(|| format!("material {} of {}", face.material, materials.len()))
      }),
    );
    report(
      "faces of a material with no compiler shader, which xrLC would read past its library for",
      Self::find(&project.faces, |face| {
        materials
          .get(usize::from(face.material))
          .is_some_and(|material| material.compiler_shader == CompilerShaders::NONE)
          .then(|| format!("material {}", face.material))
      }),
    );
    report(
      "faces of a game material past xrLC's limit",
      Self::find(&project.faces, |face| {
        (face.game_material >= Self::GAME_MATERIAL_LIMIT).then(|| format!("game material {}", face.game_material))
      }),
    );
    report(
      "materials naming a texture or shader the project lacks",
      Self::find(materials, |material| {
        (usize::from(material.texture) >= project.textures.len()
          || usize::from(material.shader) >= project.render_shaders.len()
          || (material.compiler_shader != CompilerShaders::NONE
            && usize::from(material.compiler_shader) >= project.compiler_shaders.len()))
        .then(|| {
          format!(
            "texture {} of {}, shader {} of {}, compiler shader {} of {}",
            material.texture,
            project.textures.len(),
            material.shader,
            project.render_shaders.len(),
            material.compiler_shader,
            project.compiler_shaders.len()
          )
        })
      }),
    );

    if findings.is_empty() {
      Ok(())
    } else {
      Err(XrfError::invalid(format!(
        "The project cannot be compiled: {}",
        findings.join("; ")
      )))
    }
  }

  /// Returns the problems `finding` reports in `records`, each with its index.
  fn find<T>(records: &[T], finding: impl Fn(&T) -> Option<String>) -> Vec<String> {
    records
      .iter()
      .enumerate()
      .filter_map(|(index, record)| finding(record).map(|found| format!("#{index}: {found}")))
      .collect()
  }
}
