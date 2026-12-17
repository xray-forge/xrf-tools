use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_item::Item;
use xrf_math::Sphere;
use xrf_vfs::{XrayLogicalPath, XrayVfsHost};
use xrf_weapon::WeaponBoneVisibility;

use crate::scene::{ModelFiles, SceneModel};

/// A model as an icon shows it: standing as bound, less the parts the icon leaves out.
pub struct IconModel {
  scene: Arc<SceneModel>,
  /// What its textures are read through.
  vfs: Arc<XrayVfsHost>,
  /// By index, each with every bone under it.
  hidden_bones: Vec<u32>,
  /// What the icon frames: the sphere around all it shows.
  sphere: Sphere,
}

impl IconModel {
  /// The model `scene`, its textures read through `vfs`, less the bones `is_hidden` names and all that hangs from them.
  ///
  /// # Errors
  ///
  /// Returns an error where nothing of it shows.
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

  /// The model of `item`, a weapon's bare of every addon it does not come with, read from `files`.
  ///
  /// # Errors
  ///
  /// Returns an error where the item names no model, or one that cannot be read or shows nothing.
  pub fn read_item(item: &Item, files: &ModelFiles) -> XrfResult<Self> {
    let path: &XrayLogicalPath = item
      .visual
      .as_ref()
      .ok_or_else(|| XrfError::not_found(format!("The item '{}' names no model", item.section)))?;
    let addons: Vec<WeaponBoneVisibility> = item
      .addons
      .as_ref()
      .map(|addons| addons.list_bones(|_| false))
      .unwrap_or_default();

    // A bone two addons share stands as the last of them leaves it, as the engine sets them in turn.
    Self::new(
      Arc::new(SceneModel::read(path, files)?),
      Arc::clone(files.get_vfs()),
      |bone| {
        addons
          .iter()
          .rev()
          .find(|it| it.bone == bone)
          .is_some_and(|it| !it.is_visible)
      },
    )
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
