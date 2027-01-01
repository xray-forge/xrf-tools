use crate::scene::static_scene::surface::static_surface::StaticSurface;

/// Surface to be written at its row.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticSurfaceRow {
  pub row: u32,
  pub surface: StaticSurface,
}
