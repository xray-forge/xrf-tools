use xrf_material::XraySurfaceDescriptor;
use xrf_visual::SectorSurface;

use crate::scene::static_scene::surface::static_surface_key::StaticSurfaceKey;

/// Request for a surface row: its key, the surface, and the descriptor of its shader table entry, if it has one.
#[derive(Clone)]
pub(crate) struct StaticSurfaceAsk<'a> {
  pub key: StaticSurfaceKey,
  pub surface: &'a SectorSurface,
  pub descriptor: Option<&'a XraySurfaceDescriptor>,
}
