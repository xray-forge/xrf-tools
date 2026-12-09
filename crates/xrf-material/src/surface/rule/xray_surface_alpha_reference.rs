/// The property a class reads its alpha reference from, and the value it starts from where a blender omits it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct XraySurfaceAlphaReference {
  pub property: &'static str,
  pub default: u8,
}
