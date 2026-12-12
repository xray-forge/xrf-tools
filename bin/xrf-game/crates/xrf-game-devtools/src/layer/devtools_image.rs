/// Decoded image: size in pixels and RGBA rows from the top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevtoolsImage {
  pub width: u32,
  pub height: u32,
  pub rgba: Vec<u8>,
}
