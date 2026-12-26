use serde::Serialize;
use xrf_error::{XrfError, XrfResult};
use xrf_hash::ContentKey;
use xrf_item::ItemCells;
use xrf_material::{XraySurfaceDescriptor, XrayTextureScope};
use xrf_renderer_host::TextureResolver;

use crate::scene::{IconModel, SceneModel};
use crate::settings::IconSettings;

/// Hashes everything an icon is drawn from, so that an icon cached on disk is not reused after its model, a texture or
/// a setting changed.
pub struct IconFingerprint;

impl IconFingerprint {
  /// Version of the drawing code. Raise it when a change to the code changes pictures, or old cached icons stay in use.
  const REVISION: u32 = 1;

  /// Returns the hash of the icon of `model` over `cells`; `renderer` is the host's hash of its other inputs, such as
  /// the shaders.
  ///
  /// Textures are hashed by content, so one changed in place counts as changed and one moved into an archive does not.
  ///
  /// # Errors
  ///
  /// Returns an error when a texture of the tree cannot be read.
  pub fn of(model: &IconModel, settings: &IconSettings, cells: ItemCells, renderer: [u8; 16]) -> XrfResult<[u8; 16]> {
    let scene: &SceneModel = model.get_scene();
    let textures: TextureResolver = TextureResolver::new(scene.roots.clone(), XrayTextureScope::shared(), []);
    let mut parts: Vec<[u8; 16]> = vec![
      ContentKey::of(&Self::REVISION.to_le_bytes()),
      renderer,
      Self::hash(&settings.to_capture(cells, model.get_sphere()))?,
      ContentKey::of(&settings.quality.texture_lod.to_le_bytes()),
      Self::hash(&model.get_hidden_bones())?,
      Self::hash(&scene.package.description)?,
      ContentKey::of(&scene.package.buffer),
      Self::hash(&scene.surfaces)?,
    ];

    for reference in scene.surfaces.iter().flat_map(XraySurfaceDescriptor::list_textures) {
      // A missing texture is hashed as empty.
      parts.push(ContentKey::of(
        &textures.read(model.get_vfs(), reference)?.unwrap_or_default(),
      ));
    }

    Ok(ContentKey::of(&parts.concat()))
  }

  fn hash(value: &impl Serialize) -> XrfResult<[u8; 16]> {
    serde_json::to_vec(value)
      .map(|bytes| ContentKey::of(&bytes))
      .map_err(|error| XrfError::internal(format!("An icon's description does not serialize: {error}")))
  }
}
