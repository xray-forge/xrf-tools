use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::part::overlay_image::OverlayImage;
use crate::part::overlay_image_lease::OverlayImageLease;
use crate::part::overlay_image_loader::OverlayImageLoader;

/// Images of the overlay, which any screen shows by URI with `egui::Image::new(uri)`.
///
/// Each lease has a separate URI. egui uploads the image on its first build and frees its texture when the lease is
/// dropped.
#[derive(Clone)]
pub struct OverlayImages {
  context: egui::Context,
  loader: Arc<OverlayImageLoader>,
  /// Number that ends the next URI, so no two leases share a URI or an old texture.
  next: Arc<AtomicU64>,
}

impl OverlayImages {
  /// Scheme of the served URIs.
  pub const SCHEME: &'static str = "overlay://";

  /// Creates the store of `context` and installs its loader there.
  pub fn new(context: &egui::Context) -> Self {
    let loader: Arc<OverlayImageLoader> = Arc::new(OverlayImageLoader::default());

    context.add_image_loader(Arc::clone(&loader) as Arc<dyn egui::load::ImageLoader + Send + Sync>);

    Self {
      context: context.clone(),
      loader,
      next: Arc::new(AtomicU64::new(0)),
    }
  }

  /// Serves `image` under a new URI containing `name` until the returned lease is dropped.
  ///
  /// Returns `None` when the pixels do not match the size.
  pub fn lease(&self, name: &str, image: &OverlayImage) -> Option<OverlayImageLease> {
    let size: [usize; 2] = [image.width as usize, image.height as usize];

    if size[0] == 0 || size[1] == 0 || image.rgba.len() != size[0] * size[1] * 4 {
      return None;
    }

    let uri: String = format!("{}{name}#{}", Self::SCHEME, self.next.fetch_add(1, Ordering::Relaxed));

    self.loader.set(
      uri.clone(),
      Arc::new(egui::ColorImage::from_rgba_unmultiplied(size, &image.rgba)),
    );

    Some(OverlayImageLease::new(uri, self.clone()))
  }

  /// Returns the number of leased images.
  pub fn count(&self) -> usize {
    self.loader.count()
  }

  /// Stops serving `uri` and frees its texture, when its lease is dropped.
  pub(crate) fn release(&self, uri: &str) {
    self.loader.remove(uri);
    self.context.forget_image(uri);
  }
}

impl Debug for OverlayImages {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("OverlayImages")
      .field("leased", &self.count())
      .finish_non_exhaustive()
  }
}
