use std::borrow::Cow;

use xrf_cache::{DerivedData, DerivedDataKey};
use xrf_error::XrfResult;
use xrf_icon_renderer::{IconFingerprint, IconModel, IconSettings};
use xrf_image::{PngFile, RgbaImage};
use xrf_item::ItemCells;

use crate::render::game_icon_drawer::GameIconDrawer;

/// Inventory icon drawn from a model, kept as a PNG picture.
pub(super) struct DerivedIcon<'a> {
  pub(super) drawer: &'a GameIconDrawer,
  pub(super) model: &'a IconModel,
  pub(super) settings: &'a IconSettings,
  pub(super) cells: ItemCells,
  /// Hash of the renderer's shaders (`GameIconDrawer::hash_shaders`).
  pub(super) shaders: [u8; 16],
}

impl DerivedIcon<'_> {
  /// Cache bucket of the pictures.
  const BUCKET: &'static str = "icon";
}

impl DerivedData for DerivedIcon<'_> {
  type Value = RgbaImage;

  fn get_label(&self) -> String {
    format!("the icon of '{}'", self.model.get_scene().label)
  }

  fn get_key(&self) -> XrfResult<DerivedDataKey> {
    IconFingerprint::of(self.model, self.settings, self.cells, self.shaders)
      .map(|fingerprint| DerivedDataKey::new(Self::BUCKET, fingerprint))
  }

  fn restore(&self, bytes: Vec<u8>) -> XrfResult<RgbaImage> {
    PngFile::decode(&bytes)
  }

  fn derive(&self) -> XrfResult<RgbaImage> {
    self.drawer.render(self.model, self.settings, self.cells)
  }

  fn save<'a>(&self, value: &'a RgbaImage) -> XrfResult<Cow<'a, [u8]>> {
    PngFile::encode(value).map(|png| Cow::Owned(png.bytes))
  }
}
