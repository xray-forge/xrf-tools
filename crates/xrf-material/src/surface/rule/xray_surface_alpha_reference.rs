/// Property that holds a class's alpha reference, and the default for a blender without it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct XraySurfaceAlphaReference {
  pub property: &'static str,
  pub default: u8,
}
