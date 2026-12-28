use xrf_collections::BTreeSet;

use crate::scene::static_scene::surface::static_surface::StaticSurface;

/// Texture and environment slots that surfaces sample.
#[derive(Debug, Default)]
pub(crate) struct StaticSurfaceSlots {
  pub textures: BTreeSet<u32>,
  /// Environment slots of the environment-mapped surfaces.
  pub environments: BTreeSet<u32>,
  /// Texture slots of the surfaces that draw into the distortion target.
  pub distortions: BTreeSet<u32>,
}

impl StaticSurfaceSlots {
  /// Adds the environment and distortion slots of `surface`; its other textures are added as they are requested.
  pub(crate) fn note(&mut self, surface: &StaticSurface) {
    let environment: u32 = surface.textures[StaticSurface::ENVIRONMENT];

    if environment != 0 {
      self.environments.insert(environment);
    }

    if surface.flags & StaticSurface::IS_DISTORTING != 0 {
      self.distortions.insert(surface.distortion);
    }
  }
}
