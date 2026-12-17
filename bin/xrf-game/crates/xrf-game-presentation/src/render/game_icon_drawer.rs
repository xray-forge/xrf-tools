use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use image::RgbaImage;
use xrf_cache::AppCacheStore;
use xrf_chunk::ContentHash;
use xrf_error::XrfResult;
use xrf_game_overlay::OverlayImage;
use xrf_icon_renderer::{IconFingerprint, IconModel, IconPicture, IconRenderer, IconSettings};
use xrf_item::ItemCells;
use xrf_renderer::EmbeddedShaders;

/// Draws models as inventory icons with the game's own renderer, beside the view it draws, keeping each on disk. Shared
/// by the workers that ask, who wait for their pictures in turn; never asked on the main thread.
pub(crate) struct GameIconDrawer {
  renderer: Mutex<IconRenderer>,
  /// Where pictures are kept between runs; `None` draws each anew.
  store: Option<AppCacheStore>,
}

impl GameIconDrawer {
  /// The cache pictures are kept in.
  pub(crate) const STORE: &'static str = "item-icons";

  pub(crate) fn new(renderer: IconRenderer, store: Option<AppCacheStore>) -> Self {
    Self {
      renderer: Mutex::new(renderer),
      store,
    }
  }

  /// The hash of how the renderer draws a model beside what its icon asks: by its shaders, `overrides` in place of
  /// those of their names, and its textures' quality.
  pub(crate) fn hash_drawing(overrides: &BTreeMap<String, String>, texture_lod: u32) -> [u8; 32] {
    let shaders = EmbeddedShaders::list()
      .iter()
      .map(|(name, source)| overrides.get(*name).map_or(*source, String::as_str))
      .flat_map(|source| ContentHash::of(source.as_bytes()));

    ContentHash::of(&shaders.chain(texture_lod.to_le_bytes()).collect::<Vec<u8>>())
  }

  /// The icon of `model` over `cells`, kept from before or drawn now; `drawing` is how the renderer
  /// draws (`hash_drawing`).
  ///
  /// # Errors
  ///
  /// Returns an error when a texture of the model cannot be read, nothing of it shows or the renderer cannot draw.
  pub(crate) fn draw(
    &self,
    model: &IconModel,
    settings: &IconSettings,
    cells: ItemCells,
    drawing: [u8; 32],
  ) -> XrfResult<OverlayImage> {
    let Some(store) = &self.store else {
      return self.render(model, settings, cells).map(Self::to_image);
    };
    let entry: String = format!("{}.png", IconFingerprint::of(model, settings, cells, drawing)?);

    // An entry that does not decode is drawn again and replaced.
    if let Some(icon) = store
      .read(&entry)
      .and_then(|bytes| IconPicture::decode_png(&bytes).ok())
    {
      return Ok(Self::to_image(icon));
    }

    let icon: RgbaImage = self.render(model, settings, cells)?;

    if let Err(error) = IconPicture::encode_png(&icon).and_then(|bytes| Ok(store.write(&entry, &bytes)?)) {
      log::warn!("An item's picture was not kept, so the next run draws it again: {error}");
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
