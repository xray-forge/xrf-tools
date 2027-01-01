use xrf_math::glam::Vec3;

use crate::model::sector::impostor::static_sector_impostor_corner::StaticSectorImpostorCorner;

/// Picture of an impostor from one side.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StaticSectorImpostorFacet {
  pub normal: Vec3,
  /// Corners in order around it.
  pub corners: [StaticSectorImpostorCorner; Self::CORNERS],
}

impl StaticSectorImpostorFacet {
  pub const CORNERS: usize = 4;
}
