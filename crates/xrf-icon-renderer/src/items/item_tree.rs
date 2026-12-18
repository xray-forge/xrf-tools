use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_item::{Item, ItemIconRender, ItemList};
use xrf_ltx::{LtxDialect, LtxResolution};
use xrf_vfs::XrayLogicalPath;

use crate::items::ItemIconSettings;
use crate::scene::ModelFiles;
use crate::settings::{IconRenderConfig, ModelShape};

/// A tree whose items are drawn: its files, the configs declaring the items, and the items.
pub struct ItemTree {
  pub files: ModelFiles,
  /// With where each field was written.
  pub configs: LtxResolution,
  pub list: ItemList,
}

impl ItemTree {
  /// Reads the items the configs among `files` declare under `dialect`.
  ///
  /// # Errors
  ///
  /// Returns an error when the configs do not resolve, or declare a sheet no icon can be read from.
  pub fn read(files: ModelFiles, dialect: Arc<dyn LtxDialect>) -> XrfResult<Self> {
    let configs: LtxResolution = ItemList::explain_configs(files.get_search(), files.get_roots().describe(), dialect)?;
    let list: ItemList = ItemList::of_configs(&configs.ltx, files.get_search())?;

    Ok(Self { files, configs, list })
  }

  /// How the item the section `name` declares is drawn.
  ///
  /// # Errors
  ///
  /// Returns an error when there is no such item, or its configs are wrong about how it is drawn.
  pub fn read_icon(&self, name: &str) -> XrfResult<ItemIconSettings> {
    let item: &Item = self.list.require(name)?;
    let find_shape = |path: &XrayLogicalPath| self.find_shape(path);
    let standard: IconRenderConfig = IconRenderConfig::of_configs(&self.configs.ltx, item, &find_shape)?;

    Ok(ItemIconSettings {
      configured: IconRenderConfig::read_item(&self.configs.ltx, item, &find_shape)?
        .unwrap_or_else(|| standard.clone()),
      item: item.clone(),
      standard,
      follows: self.iter_drawn_as(item).skip(1).map(String::from).collect(),
    })
  }

  /// The sections that may name what `item` is drawn by, its own first and then those it inherits from; the first that
  /// does decides.
  pub fn iter_drawn_as<'s>(&'s self, item: &'s Item) -> impl Iterator<Item = &'s str> {
    self
      .configs
      .provenance
      .list_lineage(&item.section, ItemIconRender::KEY)
      .into_iter()
  }

  /// The shape of the model at `path`, which turns an outfit, a helmet or a long model.
  pub fn find_shape(&self, path: &XrayLogicalPath) -> ModelShape {
    ModelShape::find(path, self.files.get_search())
  }
}
