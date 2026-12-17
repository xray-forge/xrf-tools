use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_item::{Item, ItemList};
use xrf_ltx::{LtxDialect, LtxResolution};
use xrf_vfs::XrayLogicalPath;

use crate::items::ItemIconSettings;
use crate::scene::ModelFiles;
use crate::settings::{IconRenderConfig, ModelRest};

/// A tree whose items are drawn: its files, the configs declaring the items, and the items.
pub struct ItemTree {
  pub files: ModelFiles,
  pub configs: Arc<LtxResolution>,
  pub list: ItemList,
}

impl ItemTree {
  /// Reads the items the configs among `files` declare under `dialect`.
  ///
  /// # Errors
  ///
  /// Returns an error when the configs do not resolve, or declare a sheet no icon can be read from.
  pub fn read(files: ModelFiles, dialect: Arc<dyn LtxDialect>) -> XrfResult<Self> {
    let configs: Arc<LtxResolution> =
      ItemList::read_configs(files.get_search(), files.get_roots().describe(), dialect)?;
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
    let find_rest = |path: &XrayLogicalPath| self.find_rest(path);
    let standard: IconRenderConfig = IconRenderConfig::of_item(item, &find_rest);

    Ok(ItemIconSettings {
      configured: IconRenderConfig::read_item(&self.configs.ltx, item, &find_rest)?.unwrap_or_else(|| standard.clone()),
      item: item.clone(),
      standard,
    })
  }

  /// How the model at `path` rests, which turns an outfit or a helmet.
  pub fn find_rest(&self, path: &XrayLogicalPath) -> ModelRest {
    ModelRest::find(path, self.files.get_search())
  }
}
