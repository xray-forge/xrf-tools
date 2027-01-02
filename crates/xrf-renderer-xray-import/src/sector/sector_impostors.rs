use xray_level::LevelVisual;
use xray_ogf::{OgfLodDefinitionChunk, OgfLodFacet, OgfLodVertex};
use xrf_collections::BTreeMap;
use xrf_math::Vector3d;
use xrf_math::glam::{Vec2, Vec3};
use xrf_renderer_contract::{
  StaticSectorImpostor, StaticSectorImpostorCorner, StaticSectorImpostorFacet, StaticSectorImpostorSurface,
};
use xrf_visual::convert_vector;

use crate::sector::sector_surface_table::SectorSurfaceTable;

/// Impostors of a sector's `MT_LOD` visuals, and which of them stands in for each tree.
///
/// The engine draws one in place of a distant clump of trees.
#[derive(Debug, Default)]
pub(crate) struct SectorImpostors {
  pub(crate) impostors: Vec<StaticSectorImpostor>,
  pub(crate) surfaces: Vec<StaticSectorImpostorSurface>,
  /// Impostor of each visual that one covers.
  pub(crate) parents: BTreeMap<u32, u32>,
}

impl SectorImpostors {
  /// Divisor that turns a byte term into `[0, 1]`, as `unpack_D3DCOLOR` does.
  const BYTE_SCALE: f32 = 255.0;

  /// Bit position of the `D3DCOLOR` alpha, which holds a corner's hemisphere term.
  const ALPHA_SHIFT: u32 = 24;

  /// Appends the impostor of one `MT_LOD` visual. Visuals of one surface must follow each other.
  pub(crate) fn push(
    &mut self,
    visual: &LevelVisual,
    definition: &OgfLodDefinitionChunk,
    surfaces: &SectorSurfaceTable<'_>,
  ) {
    let radius: f32 = visual.header.bounding_sphere.radius;
    let center: Vec3 = Self::convert(&visual.header.bounding_sphere.center);
    let shader_id: u16 = visual.header.shader_id;

    for child in &visual.children {
      self.parents.insert(*child, self.impostors.len() as u32);
    }

    if self.surfaces.last().is_none_or(|surface| surface.id != shader_id) {
      self.surfaces.push(surfaces.get_impostor(shader_id));
    }

    self.impostors.push(StaticSectorImpostor {
      sphere: center.extend(radius),
      factor: OgfLodDefinitionChunk::get_lod_factor(&visual.header.bounding_box, radius),
      surface: self.surfaces.len() as u32 - 1,
      facets: definition.facets.each_ref().map(Self::read_facet),
    });
  }

  fn read_facet(facet: &OgfLodFacet) -> StaticSectorImpostorFacet {
    StaticSectorImpostorFacet {
      normal: Self::convert(&facet.get_normal()),
      corners: facet.vertices.each_ref().map(Self::read_corner),
    }
  }

  fn read_corner(corner: &OgfLodVertex) -> StaticSectorImpostorCorner {
    StaticSectorImpostorCorner {
      position: Self::convert(&corner.position),
      uv: Vec2::new(corner.texture_coordinate.x, corner.texture_coordinate.y),
      sky_visibility: f32::from((corner.rgb_hemi >> Self::ALPHA_SHIFT) as u8) / Self::BYTE_SCALE,
      sun: f32::from(corner.sun) / Self::BYTE_SCALE,
    }
  }

  fn convert(vector: &Vector3d) -> Vec3 {
    Vec3::from(&convert_vector(vector))
  }
}
