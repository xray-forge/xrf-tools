use crate::part::overlay_images::OverlayImages;

/// Lease of an image served at its URI; dropping it frees the image and its texture.
#[derive(Debug)]
pub struct OverlayImageLease {
  uri: String,
  images: OverlayImages,
}

impl OverlayImageLease {
  pub(crate) fn new(uri: String, images: OverlayImages) -> Self {
    Self { uri, images }
  }

  /// Returns the URI that screens show the image by.
  pub fn get_uri(&self) -> &str {
    &self.uri
  }
}

impl Drop for OverlayImageLease {
  fn drop(&mut self) {
    self.images.release(&self.uri);
  }
}
