use bytemuck::cast_slice;
use serde::Serialize;
use xrf_collections::BTreeSet;
use xrf_error::{XrfError, XrfResult};
use xrf_hash::ContentKey;
use xrf_item::ItemCells;
use xrf_material_xray_import::{XraySurfaceDescriptor, XrayTextureScope};
use xrf_model_gltf_import::ModelImageReference;
use xrf_renderer_host::TextureResolver;
use xrf_vfs::XraySearch;
use xrf_visual::VisualMesh;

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
      Self::hash(&settings.quality.texture_quality)?,
      Self::hash(&model.get_hidden_bones())?,
      Self::hash(&scene.package.description)?,
      Self::hash(&scene.surfaces)?,
    ];

    parts.extend(scene.package.meshes.iter().flatten().map(|mesh| Self::hash_mesh(mesh)));

    for reference in scene.surfaces.iter().flat_map(XraySurfaceDescriptor::list_textures) {
      // A missing texture is hashed as empty.
      parts.push(ContentKey::of(
        &textures.read(model.get_vfs(), reference)?.unwrap_or_default(),
      ));
    }

    // Parts of a model often share a picture that it brings.
    let images: BTreeSet<&str> = scene
      .package
      .description
      .submeshes
      .iter()
      .filter_map(|submesh| submesh.texture_name.as_deref())
      .collect();
    let search: XraySearch = model.get_vfs().search(&scene.roots)?;

    for image in images.into_iter().filter_map(ModelImageReference::parse) {
      parts.push(ContentKey::of(&image.read_bytes(&search)?));
    }

    Ok(ContentKey::of(&parts.concat()))
  }

  /// Hashes the vertices and triangles of a mesh.
  fn hash_mesh(mesh: &VisualMesh) -> [u8; 16] {
    // Names every list, so that a new one cannot be left out.
    let VisualMesh {
      positions,
      normals,
      tangents,
      binormals,
      uvs,
      skin,
      indices,
    } = mesh;
    let mut lists: Vec<&[u8]> = vec![
      cast_slice(positions),
      cast_slice(normals),
      cast_slice(tangents),
      cast_slice(binormals),
      cast_slice(uvs),
      cast_slice(indices),
    ];

    if let Some(skin) = skin {
      lists.extend([cast_slice(&skin.bones), cast_slice(&skin.weights)]);
    }

    ContentKey::of(
      &lists
        .into_iter()
        .map(ContentKey::of)
        .collect::<Vec<[u8; 16]>>()
        .concat(),
    )
  }

  fn hash(value: &impl Serialize) -> XrfResult<[u8; 16]> {
    serde_json::to_vec(value)
      .map(|bytes| ContentKey::of(&bytes))
      .map_err(|error| XrfError::internal(format!("An icon's description does not serialize: {error}")))
  }
}
