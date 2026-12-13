use std::sync::Arc;

/// A save's thumbnail as the saves window shows it: `width` by `height` RGBA pixels, row by row, and the key its texture
/// is kept under while its row shows, which changes when the save is written again.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UiSavesThumbnail {
  pub key: String,
  pub width: usize,
  pub height: usize,
  pub rgba: Arc<[u8]>,
}

impl UiSavesThumbnail {
  /// Returns whether its pixels fill its size, as a texture needs; one that does not is shown as no picture.
  pub fn is_whole(&self) -> bool {
    self.width > 0 && self.height > 0 && self.rgba.len() == self.width * self.height * 4
  }
}
