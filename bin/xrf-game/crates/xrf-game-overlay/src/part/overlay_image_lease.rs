use crate::part::overlay_images::OverlayImages;

/// An image the overlay serves at its URI while the lease is held: let go, the image and its texture are freed.
#[derive(Debug)]
pub struct OverlayImageLease {
  uri: String,
  images: OverlayImages,
}

impl OverlayImageLease {
  pub(crate) fn new(uri: String, images: OverlayImages) -> Self {
    Self { uri, images }
  }

  /// Returns the URI a screen shows the image by.
  pub fn get_uri(&self) -> &str {
    &self.uri
  }
}

impl Drop for OverlayImageLease {
  fn drop(&mut self) {
    self.images.release(&self.uri);
  }
}
