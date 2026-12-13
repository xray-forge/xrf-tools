use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::part::overlay_image::OverlayImage;
use crate::part::overlay_image_lease::OverlayImageLease;
use crate::part::overlay_image_loader::OverlayImageLoader;

/// The overlay's images, which any screen shows by URI with `egui::Image::new(uri)`, as egui's image loaders take
/// them: whoever holds an image leases it under a URI of its own, egui uploads it once on its first build, and the
/// lease let go frees its texture. The host owns the one store of its context; screens see only URIs.
#[derive(Clone)]
pub struct OverlayImages {
  context: egui::Context,
  loader: Arc<OverlayImageLoader>,
  /// The number the next lease's URI ends in, so no two leases share one, nor does a lease its texture from before.
  next: Arc<AtomicU64>,
}

impl OverlayImages {
  /// Scheme of the URIs the images are served at.
  pub const SCHEME: &'static str = "overlay://";

  /// Creates the store of `context`, installing its loader there.
  pub fn new(context: &egui::Context) -> Self {
    let loader: Arc<OverlayImageLoader> = Arc::new(OverlayImageLoader::default());

    context.add_image_loader(Arc::clone(&loader) as Arc<dyn egui::load::ImageLoader + Send + Sync>);

    Self {
      context: context.clone(),
      loader,
      next: Arc::new(AtomicU64::new(0)),
    }
  }

  /// Serves `image` under a new URI naming `name` until the lease returned is let go; `None` when its pixels do not
  /// fill its size.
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

  /// Returns how many images are leased.
  pub fn count(&self) -> usize {
    self.loader.count()
  }

  /// Serves nothing at `uri` and frees its texture, as its lease is let go.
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
