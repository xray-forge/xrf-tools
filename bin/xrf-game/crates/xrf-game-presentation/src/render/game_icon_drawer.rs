use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use image::RgbaImage;
use xrf_cache::{DerivedDataCache, DerivedDataKey};
use xrf_error::XrfResult;
use xrf_game_overlay::OverlayImage;
use xrf_hash::ContentKey;
use xrf_icon_renderer::{IconFingerprint, IconModel, IconPicture, IconRenderer, IconSettings};
use xrf_item::ItemCells;
use xrf_renderer::EmbeddedShaders;

/// Draws models as inventory icons with the game's own renderer, beside the view it draws, keeping each on disk. Shared
/// by the workers that ask, who wait for their pictures in turn; never asked on the main thread.
pub(crate) struct GameIconDrawer {
  renderer: Mutex<IconRenderer>,
  /// Where pictures are kept between runs; `None` draws each anew.
  store: Option<Arc<dyn DerivedDataCache>>,
}

impl GameIconDrawer {
  /// The cache pictures are kept in.
  pub(crate) const STORE: &'static str = "item-icons";

  /// The bucket a picture is kept in, as a PNG, by its fingerprint (`IconFingerprint`).
  const BUCKET: &'static str = "icon";

  pub(crate) fn new(renderer: IconRenderer, store: Option<Arc<dyn DerivedDataCache>>) -> Self {
    Self {
      renderer: Mutex::new(renderer),
      store,
    }
  }

  /// The hash of the shaders the renderer draws by, `overrides` in place of those of their names: all that decides a
  /// picture beside what its icon asks.
  pub(crate) fn hash_shaders(overrides: &BTreeMap<String, String>) -> [u8; 16] {
    let shaders = EmbeddedShaders::list()
      .iter()
      .map(|(name, source)| overrides.get(*name).map_or(*source, String::as_str))
      .flat_map(|source| ContentKey::of(source.as_bytes()));

    ContentKey::of(&shaders.collect::<Vec<u8>>())
  }

  /// The icon of `model` over `cells`, kept from before or drawn now; `shaders` are the renderer's
  /// (`hash_shaders`).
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

    // An entry that does not decode is drawn again and replaced.
    if let Some(icon) = store.get(key).and_then(|bytes| IconPicture::decode_png(&bytes).ok()) {
      return Ok(Self::to_image(icon));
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
