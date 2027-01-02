use xrf_material::Material;
use xrf_renderer_contract::{StaticModelPart, StaticSectorSurface};

/// Request for a surface row: a material, and what the place it is drawn in adds to it.
#[derive(Clone)]
pub(crate) struct StaticSurfaceRequest<'a> {
  /// Index of a level's material, by which its surfaces share a row, or number of a model's colour. The flat colour
  /// depends on it alone.
  pub id: u16,
  pub material: &'a Material,
  /// Lightmap of the sky's and the sun's share of light, for a surface lit with the scene.
  pub sky_visibility: Option<&'a str>,
  /// Lightmap of baked light, for a surface blended over the lit scene.
  pub lightmap: Option<&'a str>,
}

impl<'a> StaticSurfaceRequest<'a> {
  /// Returns the request for a level's `surface`, whose index finds its material among the level's `materials`. One
  /// that has none there is drawn in a flat colour.
  pub(crate) fn of_level(surface: &'a StaticSectorSurface, materials: &'a [Material]) -> Self {
    Self {
      id: surface.material,
      material: materials.get(surface.material as usize).unwrap_or(&Material::DEFAULT),
      sky_visibility: surface.sky_visibility.as_deref(),
      lightmap: surface.lightmap.as_deref(),
    }
  }
}

impl<'a> From<&'a StaticModelPart> for StaticSurfaceRequest<'a> {
  fn from(part: &'a StaticModelPart) -> Self {
    Self {
      id: part.color_id,
      material: &part.material,
      sky_visibility: None,
      lightmap: None,
    }
  }
}
