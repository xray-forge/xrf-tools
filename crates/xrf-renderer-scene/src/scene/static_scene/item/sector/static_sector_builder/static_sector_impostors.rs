use xrf_math::glam::Vec4;
use xrf_renderer_contract::{
  StaticSector, StaticSectorImpostor, StaticSectorImpostorCorner, StaticSectorImpostorFacet,
  StaticSectorImpostorSurface,
};

use crate::scene::static_scene::geometry::static_impostor::StaticImpostor;
use crate::scene::static_scene::geometry::static_impostor_corner::StaticImpostorCorner;
use crate::scene::static_scene::item::sector::static_sector_builder::StaticSectorBuilder;
use crate::scene::static_scene::item::sector::static_surface_descriptor::StaticSurfaceDescriptor;

impl StaticSectorBuilder<'_> {
  /// Appends the sector's impostors in its order; one without a surface is never drawn.
  pub(super) fn put_impostors(&mut self) {
    let sector: &StaticSector = self.sector;
    let first_surface: u32 = self.surfaces.len() as u32 + 1;

    self.surfaces.extend(
      sector
        .impostor_surfaces
        .iter()
        .cloned()
        .map(StaticSurfaceDescriptor::Impostor),
    );

    for impostor in &sector.impostors {
      let surface: Option<&StaticSectorImpostorSurface> = sector.impostor_surfaces.get(impostor.surface as usize);

      self.writer.impostors.push(StaticImpostor {
        sphere: if surface.is_some() {
          impostor.sphere
        } else {
          impostor.sphere.truncate().extend(-1.0)
        },
        normals: impostor.facets.each_ref().map(|facet| facet.normal.extend(0.0)),
        factor: impostor.factor,
        surface: surface.map_or(0, |_| first_surface + impostor.surface),
        _pad: [0; 2],
      });
      self.writer.corners.push(Self::list_corners(impostor));
      self
        .writer
        .impostor_shaders
        .push(surface.map_or(0, |surface| surface.id));
    }
  }

  /// Lists an impostor's corners facet by facet.
  fn list_corners(impostor: &StaticSectorImpostor) -> [StaticImpostorCorner; StaticImpostor::CORNERS] {
    std::array::from_fn(|index| {
      let facet: &StaticSectorImpostorFacet = &impostor.facets[index / StaticSectorImpostorFacet::CORNERS];
      let corner: &StaticSectorImpostorCorner = &facet.corners[index % StaticSectorImpostorFacet::CORNERS];

      StaticImpostorCorner {
        position: corner.position.extend(corner.sky_visibility),
        shading: Vec4::new(corner.uv.x, corner.uv.y, corner.sun, 0.0),
      }
    })
  }
}
