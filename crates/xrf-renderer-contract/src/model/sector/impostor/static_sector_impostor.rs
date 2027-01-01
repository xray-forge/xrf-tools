use xrf_math::glam::Vec4;

use crate::model::sector::impostor::static_sector_impostor_facet::StaticSectorImpostorFacet;

/// Flat pictures of a group of a sector's places, drawn in their stead from afar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaticSectorImpostor {
  /// World bounding sphere, as centre and radius.
  pub sphere: Vec4,
  /// Share of the sphere's area on the screen that the pictures fill.
  pub factor: f32,
  /// Index in the sector's impostor surfaces.
  pub surface: u32,
  /// Pictures taken from each side.
  pub facets: [StaticSectorImpostorFacet; Self::FACETS],
}

impl StaticSectorImpostor {
  pub const FACETS: usize = 8;
}
