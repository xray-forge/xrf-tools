use xrf_material::XraySurfaceDescriptor;

/// Surface of a level's shader table entry, with its shader name.
pub(crate) struct NamedSurface<'a> {
  pub shader: &'a str,
  pub surface: &'a XraySurfaceDescriptor,
}
