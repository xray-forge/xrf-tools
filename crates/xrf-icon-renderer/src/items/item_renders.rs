use image::RgbaImage;
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_item::Item;
use xrf_vfs::XrayLogicalPath;

use crate::items::ItemTree;
use crate::renderer::IconRenderer;
use crate::settings::{IconQuality, IconRenderConfig};

/// The items of a tree drawn from their models, by section: how each is, or why its configs do not say. An item left
/// out is not drawn.
pub struct ItemRenders<'a> {
  tree: &'a ItemTree,
  quality: IconQuality,
  renders: HashMap<String, Result<IconRenderConfig, String>>,
}

impl<'a> ItemRenders<'a> {
  /// The items of `tree` drawn at `quality`, none yet.
  pub fn new(tree: &'a ItemTree, quality: IconQuality) -> Self {
    Self {
      tree,
      quality,
      renders: HashMap::default(),
    }
  }

  /// Every item of `tree` drawn at `quality` as its configs say; one whose configs are wrong is kept with why, so it
  /// fails alone.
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

  /// The same with the items `unsaved` names drawn as it says, and every other as [`crate::ItemRenderEdit`] would leave
  /// it once that is written: an item that inherits how it is drawn from one of them follows it. The editor's page
  /// keeps the same rule as `EquipmentDocumentService.resolve`, its twin, to show what this draws; the two are tested
  /// on the same cases.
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

  /// Draws `item` as `render` says.
  pub fn insert(&mut self, item: &Item, render: IconRenderConfig) {
    self.renders.insert(item.section.clone(), Ok(render));
  }

  /// The model `item` is drawn from, or `None` where it is not drawn.
  pub fn find_model(&self, item: &Item) -> Option<XrayLogicalPath> {
    self.renders.get(&item.section)?;

    self
      .find_render(item)
      .and_then(|render| render.visual.clone())
      .or_else(|| item.visual.clone())
  }

  /// How `item` is drawn, or why its configs do not say; `None` where it is not drawn. Two items alike in all else and
  /// answering the same here are drawn alike from the same files.
  pub fn get_render(&self, item: &Item) -> Option<&Result<IconRenderConfig, String>> {
    self.renders.get(&item.section)
  }

  /// How `item` is drawn, or `None` where it is not or its configs are wrong.
  pub(crate) fn find_render(&self, item: &Item) -> Option<&IconRenderConfig> {
    self.get_render(item)?.as_ref().ok()
  }

  /// Draws `item` with `icons`, waiting for it.
  ///
  /// # Errors
  ///
  /// Returns an error when its configs are wrong, its model does not read or shows nothing; an internal one where it is
  /// not drawn at all or the renderer cannot draw.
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
