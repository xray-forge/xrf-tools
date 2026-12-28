use std::sync::{Arc, Mutex, PoisonError};

use image::RgbaImage;
use xrf_cache::{DerivedDataCache, DerivedDataKey};
use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_game_overlay::OverlayImage;
use xrf_hash::ContentKey;
use xrf_icon_renderer::{IconFingerprint, IconModel, IconPicture, IconRenderer, IconSettings};
use xrf_item::ItemCells;
use xrf_renderer::EmbeddedShaders;

/// Draws models as inventory icons with the game's own renderer, and caches each picture on disk.
///
/// Workers share it and wait in turn, so it must not be called on the main thread.
pub(crate) struct GameIconDrawer {
  renderer: Mutex<IconRenderer>,
  /// Cache of pictures between runs; `None` draws each again.
  store: Option<Arc<dyn DerivedDataCache>>,
}

impl GameIconDrawer {
  /// Name of the cache.
  pub(crate) const STORE: &'static str = "item-icons";

  /// Bucket of the cache, which holds PNG pictures by fingerprint (`IconFingerprint`).
  const BUCKET: &'static str = "icon";

  pub(crate) fn new(renderer: IconRenderer, store: Option<Arc<dyn DerivedDataCache>>) -> Self {
    Self {
      renderer: Mutex::new(renderer),
      store,
    }
  }

  /// Returns the hash of the renderer's shaders, with `overrides` replacing those of the same names.
  ///
  /// Together with an icon's own fingerprint, it decides the picture.
  pub(crate) fn hash_shaders(overrides: &BTreeMap<String, String>) -> [u8; 16] {
    let shaders = EmbeddedShaders::list()
      .iter()
      .map(|(name, source)| overrides.get(*name).map_or(*source, String::as_str))
      .flat_map(|source| ContentKey::of(source.as_bytes()));

    ContentKey::of(&shaders.collect::<Vec<u8>>())
  }

  /// Returns the icon of `model` over `cells`, from the cache or drawn now.
  ///
  /// `shaders` is the hash of the renderer's shaders (`hash_shaders`).
  ///
  /// # Errors
  ///
  /// Returns an error when a texture of the model cannot be read, nothing of it shows or the renderer cannot draw.
  pub(crate) fn draw(
    &self,
    model: &IconModel,
    settings: &IconSettings,
    cells: ItemCells,
    shaders: [u8; 16],
  ) -> XrfResult<OverlayImage> {
    let Some(store) = &self.store else {
      return self.render(model, settings, cells).map(Self::to_image);
    };
    let key: DerivedDataKey = DerivedDataKey::new(Self::BUCKET, IconFingerprint::of(model, settings, cells, shaders)?);

    if let Some(bytes) = store.get(key) {
      match IconPicture::decode_png(&bytes) {
        Ok(icon) => return Ok(Self::to_image(icon)),
        // An entry that does not decode is drawn again and replaced.
        Err(_) => store.refuse(key),
      }
    }

    let icon: RgbaImage = self.render(model, settings, cells)?;

    match IconPicture::encode_png(&icon) {
      Ok(bytes) => store.put(key, &bytes),
      Err(error) => log::warn!("An item's picture was not kept, so the next run draws it again: {error}"),
    }

    Ok(Self::to_image(icon))
  }

  fn render(&self, model: &IconModel, settings: &IconSettings, cells: ItemCells) -> XrfResult<RgbaImage> {
    self
      .renderer
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .render(model, settings, cells)
  }

  fn to_image(icon: RgbaImage) -> OverlayImage {
    let (width, height): (u32, u32) = icon.dimensions();

    OverlayImage {
      width,
      height,
      rgba: icon.into_raw(),
    }
  }
}
