/// Decoded image: size in pixels and RGBA rows from the top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverlayImage {
  pub width: u32,
  pub height: u32,
  pub rgba: Vec<u8>,
}
