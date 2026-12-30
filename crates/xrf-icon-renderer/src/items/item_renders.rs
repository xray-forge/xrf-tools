use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_image::RgbaImage;
use xrf_item::Item;
use xrf_vfs::XrayLogicalPath;

use crate::items::ItemTree;
use crate::renderer::IconRenderer;
use crate::settings::{IconQuality, IconRenderConfig};

/// Items of a tree drawn from their models, each with its settings or the error in its configs.
///
/// Items that are absent are not drawn.
pub struct ItemRenders<'a> {
  tree: &'a ItemTree,
  quality: IconQuality,
  renders: HashMap<String, Result<IconRenderConfig, String>>,
}

impl<'a> ItemRenders<'a> {
  /// Creates an empty set of renders for `tree` at `quality`.
  pub fn new(tree: &'a ItemTree, quality: IconQuality) -> Self {
    Self {
      tree,
      quality,
      renders: HashMap::default(),
    }
  }

  /// Reads the settings of every item of `tree` from its configs; an item whose configs are wrong keeps the error, and
  /// the others still draw.
  pub fn of_configs(tree: &'a ItemTree, quality: IconQuality) -> Self {
    let mut renders: Self = Self::new(tree, quality);

    for item in &tree.list.items {
      match IconRenderConfig::read_item(&tree.configs.ltx, item, &|path| tree.find_shape(path)) {
        Ok(Some(render)) => renders.insert(item, render),
        Ok(None) => {}
        Err(error) => {
          renders.renders.insert(item.section.clone(), Err(error.to_string()));
        }
      }
    }

    renders
  }

  /// Replaces the settings of the items in `unsaved`, and of the items that inherit from them, as
  /// [`crate::ItemRenderEdit`] would once written.
  ///
  /// `EquipmentDocumentService.resolve` in the editor's page applies the same rule and is tested on the same cases.
  pub fn with_unsaved(mut self, unsaved: &HashMap<String, IconRenderConfig>) -> Self {
    let tree: &'a ItemTree = self.tree;

    for item in &tree.list.items {
      if let Some(render) = tree.iter_drawn_as(item).find_map(|section| unsaved.get(section)) {
        self.insert(item, render.clone());
      }
    }

    self
  }

  pub fn get_tree(&self) -> &'a ItemTree {
    self.tree
  }

  pub fn get_quality(&self) -> IconQuality {
    self.quality
  }

  /// Sets the settings of `item`.
  pub fn insert(&mut self, item: &Item, render: IconRenderConfig) {
    self.renders.insert(item.section.clone(), Ok(render));
  }

  /// Finds the model `item` is drawn from, or returns `None` when it is not drawn.
  pub fn find_model(&self, item: &Item) -> Option<XrayLogicalPath> {
    self.renders.get(&item.section)?;

    self
      .find_render(item)
      .and_then(|render| render.visual.clone())
      .or_else(|| item.visual.clone())
  }

  /// Returns the settings of `item` or the error in its configs, or `None` when it is not drawn.
  ///
  /// Two items that are otherwise alike and return the same here are drawn alike from the same files.
  pub fn get_render(&self, item: &Item) -> Option<&Result<IconRenderConfig, String>> {
    self.renders.get(&item.section)
  }

  /// Finds the settings of `item`, or returns `None` when it is not drawn or its configs are wrong.
  pub(crate) fn find_render(&self, item: &Item) -> Option<&IconRenderConfig> {
    self.get_render(item)?.as_ref().ok()
  }

  /// Draws `item` with `icons` and waits for the picture.
  ///
  /// # Errors
  ///
  /// Returns an error when the item's configs are wrong, or its model cannot be read or shows nothing, and an internal
  /// error when the item is not drawn at all or the renderer cannot draw.
  pub fn draw(&self, item: &Item, icons: &mut IconRenderer) -> XrfResult<RgbaImage> {
    let render: &IconRenderConfig = self
      .renders
      .get(&item.section)
      .ok_or_else(|| XrfError::internal(format!("The item '{}' is not drawn from a model", item.section)))?
      .as_ref()
      .map_err(|error| XrfError::invalid(error.clone()))?;

    icons.render_item(item, render, self.quality, &self.tree.files)
  }
}
