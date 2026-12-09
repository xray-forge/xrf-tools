use xrf_material::XraySurfaceDescriptor;

/// A surface a level's shader table names, with its shader.
pub(crate) struct NamedSurface<'a> {
  pub shader: &'a str,
  pub surface: &'a XraySurfaceDescriptor,
}
