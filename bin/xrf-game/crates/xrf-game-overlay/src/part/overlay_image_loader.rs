use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use egui::load::{ImageLoadResult, ImageLoader, ImagePoll, LoadError, SizeHint};

use crate::part::overlay_images::OverlayImages;

/// egui's loader of the overlay's images: it serves each image leased, by its URI, to `egui::Image` and to egui's
/// texture loader, which uploads it once and frees it once the URI is forgotten. URIs of another scheme are left to
/// other loaders.
#[derive(Debug, Default)]
pub(crate) struct OverlayImageLoader {
  images: Mutex<BTreeMap<String, Arc<egui::ColorImage>>>,
}

impl OverlayImageLoader {
  /// Serves `image` at `uri` until removed.
  pub(crate) fn set(&self, uri: String, image: Arc<egui::ColorImage>) {
    self.lock().insert(uri, image);
  }

  /// Serves nothing at `uri` any longer.
  pub(crate) fn remove(&self, uri: &str) {
    self.lock().remove(uri);
  }

  /// Returns how many images it serves.
  pub(crate) fn count(&self) -> usize {
    self.lock().len()
  }

  fn lock(&self) -> MutexGuard<'_, BTreeMap<String, Arc<egui::ColorImage>>> {
    self.images.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl ImageLoader for OverlayImageLoader {
  fn id(&self) -> &str {
    egui::load::generate_loader_id!(OverlayImageLoader)
  }

  fn load(&self, _: &egui::Context, uri: &str, _: SizeHint) -> ImageLoadResult {
    if !uri.starts_with(OverlayImages::SCHEME) {
      return Err(LoadError::NotSupported);
    }

    match self.lock().get(uri) {
      Some(image) => Ok(ImagePoll::Ready {
        image: Arc::clone(image),
      }),
      None => Err(LoadError::Loading(format!("no image is leased at '{uri}'"))),
    }
  }

  // The images are their leases' to let go: a forget evicts egui's textures of them alone.
  fn forget(&self, _: &str) {}

  fn forget_all(&self) {}

  fn byte_size(&self) -> usize {
    self.lock().values().map(|image| size_of_val(image.pixels())).sum()
  }
}
