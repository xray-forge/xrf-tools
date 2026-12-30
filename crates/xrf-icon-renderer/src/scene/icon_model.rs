use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_item::Item;
use xrf_math::Sphere;
use xrf_vfs::{XrayLogicalPath, XrayVfsHost};
use xrf_weapon::WeaponBoneVisibility;

use crate::scene::{ModelFiles, SceneModel};
use crate::settings::IconRenderConfig;

/// Model as an icon shows it: in its bind pose, without the parts the icon hides.
pub struct IconModel {
  scene: Arc<SceneModel>,
  /// File system the textures are read through.
  vfs: Arc<XrayVfsHost>,
  /// Indices of the hidden bones, including every bone under them.
  hidden_bones: Vec<u32>,
  /// Sphere around everything visible, which the icon frames.
  sphere: Sphere,
}

impl IconModel {
  /// Creates the icon model of `scene`, hiding the bones `is_hidden` selects and every bone under them; textures are
  /// read through `vfs`.
  ///
  /// # Errors
  ///
  /// Returns an error when nothing of the model is visible.
  pub fn new(scene: Arc<SceneModel>, vfs: Arc<XrayVfsHost>, is_hidden: impl Fn(&str) -> bool) -> XrfResult<Self> {
    let hidden_bones: Vec<u32> = scene.list_hidden_bones(is_hidden);
    let sphere: Sphere = scene
      .measure(None, &hidden_bones)
      .ok_or_else(|| XrfError::invalid(format!("The model '{}' draws nothing", scene.label)))?;

    Ok(Self {
      scene,
      vfs,
      hidden_bones,
      sphere,
    })
  }

  /// Reads the model that `config` draws `item` from, without the bones `config` hides and without the addons a weapon
  /// does not come with.
  ///
  /// # Errors
  ///
  /// Returns an error when neither `config` nor `item` names a model, or the model cannot be read, lacks a bone to hide
  /// or shows nothing.
  pub fn read_item(item: &Item, config: &IconRenderConfig, files: &ModelFiles) -> XrfResult<Self> {
    let addons: Vec<WeaponBoneVisibility> = item
      .addons
      .as_ref()
      .map(|addons| addons.list_bones(|_| false))
      .unwrap_or_default();

    Self::read_item_without(item, config, files, |bone| {
      // The last addon that sets a shared bone decides, because the engine applies them in order.
      addons
        .iter()
        .rev()
        .find(|it| it.bone == bone)
        .is_some_and(|it| !it.is_visible)
    })
  }

  /// Reads the model that `config` draws `item` from, without the bones `config` hides and those `is_hidden` selects.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::read_item`] does.
  pub fn read_item_without(
    item: &Item,
    config: &IconRenderConfig,
    files: &ModelFiles,
    is_hidden: impl Fn(&str) -> bool,
  ) -> XrfResult<Self> {
    let path: &XrayLogicalPath = config
      .visual
      .as_ref()
      .or(item.visual.as_ref())
      .ok_or_else(|| XrfError::not_found(format!("The item '{}' names no model", item.section)))?;
    let scene: Arc<SceneModel> = Arc::new(SceneModel::read(path, files)?);

    scene.require_bones(&config.hidden_bones)?;

    Self::new(scene, Arc::clone(files.get_vfs()), |bone| {
      config.hidden_bones.iter().any(|it| it == bone) || is_hidden(bone)
    })
  }

  pub fn get_scene(&self) -> &Arc<SceneModel> {
    &self.scene
  }

  pub fn get_vfs(&self) -> &Arc<XrayVfsHost> {
    &self.vfs
  }

  pub fn get_hidden_bones(&self) -> &[u32] {
    &self.hidden_bones
  }

  pub fn get_sphere(&self) -> &Sphere {
    &self.sphere
  }
}
