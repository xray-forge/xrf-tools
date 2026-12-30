use xrf_material::XraySurfaceDescriptor;
use xrf_visual::SectorSurface;

/// Request for a surface row: the surface and the descriptor of its shader table entry, if it has one.
#[derive(Clone)]
pub(crate) struct StaticSurfaceRequest<'a> {
  pub surface: &'a SectorSurface,
  pub descriptor: Option<&'a XraySurfaceDescriptor>,
}
