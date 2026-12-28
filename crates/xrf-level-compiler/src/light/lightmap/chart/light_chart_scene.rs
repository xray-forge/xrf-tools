use xray_level::BuildPrjFile;
use xrf_geometry::FaceArea;
use xrf_math::Vector3d;

use crate::geometry::mesh::geometry_mesh::GeometryMesh;
use crate::geometry::surface::geometry_normals::GeometryNormals;
use crate::input::compiler_shaders::CompilerShaders;
use crate::input::compiler_texture::CompilerTexture;

/// Geometry, material and bake settings that lightmap charts are cut, sized and sampled by.
pub struct LightChartScene<'a> {
  pub mesh: &'a GeometryMesh,
  pub normals: &'a GeometryNormals,
  /// Normal of each face, `Face::N` (`Face::CalcNormal`).
  pub face_normals: Vec<Vector3d>,
  /// Area of each face, `Face::CalcArea`.
  pub areas: Vec<f32>,
  /// Lightmap density of each material's compiler shader, `lm_density`; 0 for one with no compiler shader.
  pub densities: Vec<f32>,
  /// Whether each material's faces are rendered.
  pub is_rendered: Vec<bool>,
  /// Whether each material's faces are lightmapped: rendered, not vertex-lit, and not of a texture lit implicitly.
  pub is_lightmapped: Vec<bool>,
  /// Sector of each material, which orders the charts in packing.
  pub sectors: Vec<u16>,
  /// Lightmap texels a metre.
  pub pixels_per_meter: f32,
  /// Samples a lightmap texel: 1 and 9 are kept, any other value means 4 (`Jitter_Select`).
  pub jitter_samples: u32,
  /// Angle in degrees beyond which faces do not share a smoothed normal.
  pub smooth_angle: f32,
}

impl<'a> LightChartScene<'a> {
  /// Sample offsets of `Jitter_Select` in half texels, for 1, 4 and 9 samples a texel.
  const JITTER_1: [[f32; 2]; 1] = [[0.0, 0.0]];
  const JITTER_4: [[f32; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
  const JITTER_9: [[f32; 2]; 9] = [
    [-1.0, -1.0],
    [0.0, -1.0],
    [1.0, -1.0],
    [-1.0, 0.0],
    [0.0, 0.0],
    [1.0, 0.0],
    [-1.0, 1.0],
    [0.0, 1.0],
    [1.0, 1.0],
  ];

  /// Creates the scene of `mesh` with its split vertices `normals`, for a bake at `pixels_per_meter` with
  /// `jitter_samples` a texel.
  pub(crate) fn of(
    mesh: &'a GeometryMesh,
    normals: &'a GeometryNormals,
    project: &BuildPrjFile,
    shaders: &CompilerShaders,
    textures: &[CompilerTexture],
    pixels_per_meter: f32,
    jitter_samples: u32,
  ) -> Self {
    let (face_normals, areas): (Vec<Vector3d>, Vec<f32>) = mesh
      .faces
      .iter()
      .map(|face| {
        let corners: [Vector3d; 3] = face.get_corners(&mesh.vertices);

        (GeometryNormals::get_face_normal(&corners), FaceArea::of(&corners))
      })
      .unzip();
    let materials = 0..u16::try_from(project.materials.len()).unwrap_or(u16::MAX);

    Self {
      mesh,
      normals,
      face_normals,
      areas,
      densities: materials
        .clone()
        .map(|material| shaders.get(material).map_or(0.0, |shader| shader.lightmap_density))
        .collect(),
      is_rendered: materials
        .clone()
        .map(|material| shaders.get(material).is_some_and(|shader| shader.is_rendered()))
        .collect(),
      is_lightmapped: materials
        .map(|material| {
          let is_implicitly_lit: bool = project
            .materials
            .get(usize::from(material))
            .and_then(|entry| textures.get(usize::from(entry.texture)))
            .is_some_and(|texture| texture.is_implicitly_lit);

          shaders
            .get(material)
            .is_some_and(|shader| shader.is_rendered() && !shader.is_vertex_lit())
            && !is_implicitly_lit
        })
        .collect(),
      sectors: project.materials.iter().map(|material| material.sector).collect(),
      pixels_per_meter,
      jitter_samples,
      smooth_angle: project.params.smooth_angle,
    }
  }

  /// Returns whether faces of `material` are cut into charts.
  pub(crate) fn is_charted(&self, material: u16) -> bool {
    self.is_lightmapped.get(usize::from(material)).copied().unwrap_or(false)
  }

  /// Returns the offsets of a texel's samples in half texels (`Jitter_Select`).
  pub(crate) fn get_jitter(&self) -> &'static [[f32; 2]] {
    match self.jitter_samples {
      1 => &Self::JITTER_1,
      9 => &Self::JITTER_9,
      _ => &Self::JITTER_4,
    }
  }
}
