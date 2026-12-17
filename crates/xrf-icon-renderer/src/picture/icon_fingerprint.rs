use serde::Serialize;
use xrf_chunk::ContentHash;
use xrf_error::{XrfError, XrfResult};
use xrf_item::ItemCells;
use xrf_material::{XraySurfaceDescriptor, XrayTextureScope};
use xrf_renderer_host::TextureResolver;

use crate::scene::{IconModel, SceneModel};
use crate::settings::IconSettings;

/// What names an icon by everything it is drawn from, so one kept on disk is found again and never shown once its
/// model, a texture or a setting changed.
pub struct IconFingerprint;

impl IconFingerprint {
  /// How this code draws an icon from what is hashed. Raise it with a change to that which changes pictures, or those
  /// kept from before go on showing.
  const REVISION: u32 = 1;

  /// The name of the icon of `model` over `cells`, as hexadecimal digits; `renderer` is the hash of what else the host
  /// draws it by, as its shaders.
  ///
  /// Textures are hashed by their bytes, so one changed in place or moved into an archive is told as what it holds.
  ///
  /// # Errors
  ///
  /// Returns an error when a texture the tree holds cannot be read.
  pub fn of(model: &IconModel, settings: &IconSettings, cells: ItemCells, renderer: [u8; 32]) -> XrfResult<String> {
    let scene: &SceneModel = model.get_scene();
    let textures: TextureResolver = TextureResolver::new(scene.roots.clone(), XrayTextureScope::shared(), []);
    let mut parts: Vec<[u8; 32]> = vec![
      ContentHash::of(&Self::REVISION.to_le_bytes()),
      renderer,
      Self::hash(&settings.to_capture(cells, model.get_sphere()))?,
      ContentHash::of(&settings.quality.texture_lod.to_le_bytes()),
      Self::hash(&model.get_hidden_bones())?,
      Self::hash(&scene.package.description)?,
      ContentHash::of(&scene.package.buffer),
      Self::hash(&scene.surfaces)?,
    ];

    for reference in scene.surfaces.iter().flat_map(XraySurfaceDescriptor::list_textures) {
      // One the tree lacks is drawn as missing, which is what its absence says here.
      parts.push(ContentHash::of(
        &textures.read(model.get_vfs(), reference)?.unwrap_or_default(),
      ));
    }

    Ok(
      ContentHash::of(&parts.concat())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect(),
    )
  }

  fn hash(value: &impl Serialize) -> XrfResult<[u8; 32]> {
    serde_json::to_vec(value)
      .map(|bytes| ContentHash::of(&bytes))
      .map_err(|error| XrfError::internal(format!("An icon's description does not serialize: {error}")))
  }
}
