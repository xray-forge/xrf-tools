use image::RgbaImage;
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_item::Item;
use xrf_vfs::XrayLogicalPath;

use crate::items::ItemTree;
use crate::renderer::IconRenderer;
use crate::settings::IconRenderConfig;

/// The items of a tree drawn from their models, by section: how each is, or why its configs do not say. An item left
/// out is not drawn.
pub struct ItemRenders<'a> {
  tree: &'a ItemTree,
  /// Pixels a cell of a picture spans.
  density: u32,
  renders: HashMap<String, Result<IconRenderConfig, String>>,
}

impl<'a> ItemRenders<'a> {
  /// The items of `tree` drawn at `density`, none yet.
  pub fn new(tree: &'a ItemTree, density: u32) -> Self {
    Self {
      tree,
      density,
      renders: HashMap::default(),
    }
  }

  /// Every item of `tree` drawn at `density` as its configs say; one whose configs are wrong is kept with why, so it
  /// fails alone.
  pub fn of_configs(tree: &'a ItemTree, density: u32) -> Self {
    let mut renders: Self = Self::new(tree, density);

    for item in &tree.list.items {
      match IconRenderConfig::read_item(&tree.configs.ltx, item, &|path| tree.find_rest(path)) {
        Ok(Some(render)) => renders.insert(item, render),
        Ok(None) => {}
        Err(error) => {
          renders.renders.insert(item.section.clone(), Err(error.to_string()));
        }
      }
    }

    renders
  }

  /// Draws `item` as `render` says.
  pub fn insert(&mut self, item: &Item, render: IconRenderConfig) {
    self.renders.insert(item.section.clone(), Ok(render));
  }

  /// The model `item` is drawn from, or `None` where it is not drawn.
  pub fn find_model(&self, item: &Item) -> Option<XrayLogicalPath> {
    let render: &Result<IconRenderConfig, String> = self.renders.get(&item.section)?;

    render
      .as_ref()
      .ok()
      .and_then(|render| render.visual.clone())
      .or_else(|| item.visual.clone())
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

    icons.render_item(item, render, self.density, &self.tree.files)
  }
}
