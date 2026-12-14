use xrf_collections::HashMap;
use xrf_geometry::{PointWelder, Tracer};
use xrf_level::LevelLightRole;
use xrf_math::glam::Vec3;

use crate::geometry::mesh::geometry_mesh::GeometryMesh;
use crate::geometry::surface::geometry_normals::GeometryNormals;
use crate::input::compiler_shaders::CompilerShaders;
use crate::light::point::light_color::LightColor;
use crate::light::point::light_point::LightPoint;
use crate::light::point::light_sample_point::LightSamplePoint;
use crate::light::source::light_sources::LightSources;
use crate::light::vertex::light_mean::LightMean;
use crate::shadow::shadow_materials::ShadowMaterials;

/// Every split vertex's light as xrLC leaves it (`LightVertex`, `xrLC_Light/xrLightVertex.cpp`), as `base_color`
/// stores it.
///
/// A vertex takes the sky term of the welded vertex it was split from
/// ([`LightHemisphere`](super::light_hemisphere::LightHemisphere)); a vertex-lit face's vertex also takes the static
/// light and sun from every light, halved. Among vertex-lit vertices within `EPS_L` of the first at a place, each then
/// moves toward the brightest by its faces' mean `vert_translucency`, never darker.
///
/// The vertex-lit vertices are lit as `LightPoint::light_all` lights them, neighbours in order sharing each light's
/// last blocker (`rayTrace`'s `L.tri`), which spares queries and changes no light.
pub struct LightVertices;

impl LightVertices {
  /// The light of each of `normals`' split vertices of `mesh`, by index, the welded vertices' sky terms `hemispheres`,
  /// the level's ray model in `tracer`.
  pub fn of(
    mesh: &GeometryMesh,
    normals: &GeometryNormals,
    shaders: &CompilerShaders,
    hemispheres: &[f32],
    lights: &LightSources,
    tracer: &(impl Tracer + Sync),
    shadows: &ShadowMaterials,
  ) -> Vec<LightColor> {
    let count: usize = normals.positions.len();
    let mut welded: Vec<u32> = vec![0; count];
    let mut translucency: Vec<LightMean> = vec![LightMean::default(); count];
    let mut is_vertex_lit: Vec<bool> = vec![false; count];

    for (face, corners) in mesh.faces.iter().zip(&normals.faces) {
      let shader = shaders.get(face.material);
      let value: f32 = shader.map_or(0.0, |shader| shader.vertex_translucency);
      let lit: bool = shader.is_some_and(|shader| shader.is_vertex_lit());

      for (corner, split) in corners.iter().enumerate() {
        let split: usize = *split as usize;

        welded[split] = face.vertices[corner];
        translucency[split].add(value);
        is_vertex_lit[split] |= lit;
      }
    }

    let lit_splits: Vec<usize> = (0..count).filter(|split| is_vertex_lit[*split]).collect();
    let points: Vec<LightSamplePoint> = lit_splits
      .iter()
      .map(|split| {
        LightSamplePoint::new(
          Vec3::from(&normals.positions[*split]),
          Vec3::from(&normals.normals[*split]),
        )
      })
      .collect();
    let lit: Vec<LightColor> = LightPoint::LEVEL.light_all(
      &points,
      lights,
      &[LevelLightRole::Rgb, LevelLightRole::Sun],
      tracer,
      |hit| shadows.get_opacity(hit),
    );
    let mut colors: Vec<LightColor> = vec![LightColor::default(); count];

    for (split, color) in lit_splits.iter().zip(lit) {
      colors[*split] = color.get_scaled(0.5).get_stored();
    }

    for (split, color) in colors.iter_mut().enumerate() {
      color.hemi = hemispheres[welded[split] as usize];
    }

    Self::get_translucent(normals, &colors, &is_vertex_lit, &translucency)
  }

  /// `LightVertex`'s translucency pass over the vertex-lit vertices, grouped in their order.
  fn get_translucent(
    normals: &GeometryNormals,
    colors: &[LightColor],
    is_vertex_lit: &[bool],
    translucency: &[LightMean],
  ) -> Vec<LightColor> {
    let mut welder: PointWelder = PointWelder::default();
    let mut groups: Vec<Option<u32>> = vec![None; colors.len()];
    let mut brightest: HashMap<u32, LightColor> = HashMap::new();

    for split in (0..colors.len()).filter(|split| is_vertex_lit[*split]) {
      let group: u32 = welder.weld(&normals.positions[split]);
      let entry: &mut LightColor = brightest.entry(group).or_default();
      let color: &LightColor = &colors[split];

      groups[split] = Some(group);
      *entry = LightColor {
        rgb: entry.rgb.max(color.rgb),
        hemi: entry.hemi.max(color.hemi),
        sun: entry.sun.max(color.sun),
      };
    }

    colors
      .iter()
      .zip(&groups)
      .zip(translucency)
      .map(|((color, group), translucency)| {
        let Some(group) = group else {
          return *color;
        };
        let level: f32 = LightColor::get_fixed(translucency.get());
        let other: &LightColor = &brightest[group];
        let unlevel: f32 = 1.0 - level;

        LightColor {
          rgb: color.rgb.lerp(other.rgb, level).max(color.rgb),
          hemi: (unlevel * color.hemi + level * other.hemi).max(color.hemi),
          sun: (unlevel * color.sun + level * other.sun).max(color.sun),
        }
        .get_stored()
      })
      .collect()
  }
}
