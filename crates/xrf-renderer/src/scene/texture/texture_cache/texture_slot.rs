use std::sync::Arc;

use crate::contract::report::texture::render_texture_state::RenderTextureState;
use crate::host::render_asset_source::RenderAssetSource;
use crate::scene::texture::texture_role::TextureRole;

/// One slot of the bindless array: the texture it was given to, and what it shows of it.
pub(super) struct TextureSlot {
  /// What the array binds: its texture once up, and until then, or where it cannot be had, what stands in for it.
  pub(super) view: wgpu::TextureView,
  pub(super) state: RenderTextureState,
  /// Empty for the missing texture's slot and for a freed one.
  pub(super) reference: String,
  /// What it is sampled as, which decides what stands in for it.
  pub(super) role: TextureRole,
  /// Whether it holds an uploaded distortion map with no blue.
  pub(super) is_blue_free: bool,
  /// Where its texture is read from, in whose scope its reference resolves; `None` for the missing texture's slot and
  /// for a freed one.
  pub(super) source: Option<Arc<dyn RenderAssetSource>>,
  /// Bumped each time it is freed or loaded again, so a load asked for its last texture is not uploaded into its next.
  pub(super) generation: u32,
  /// The stamp of the file it was last read from, none where it has none.
  pub(super) stamp: Option<u64>,
}

impl TextureSlot {
  /// A slot given to no texture, showing the `missing` one.
  pub(super) fn new_free(missing: wgpu::TextureView, generation: u32) -> Self {
    Self {
      view: missing,
      state: RenderTextureState::Missing,
      reference: String::new(),
      role: TextureRole::Detail,
      is_blue_free: false,
      source: None,
      generation,
      stamp: None,
    }
  }

  /// A slot given to a texture still to be loaded, its role's `neutral` standing in.
  pub(super) fn new_loading(
    reference: &str,
    role: TextureRole,
    source: &Arc<dyn RenderAssetSource>,
    neutral: wgpu::TextureView,
    generation: u32,
  ) -> Self {
    Self {
      view: neutral,
      state: RenderTextureState::Loading,
      reference: reference.to_owned(),
      role,
      is_blue_free: false,
      source: Some(Arc::clone(source)),
      generation,
      stamp: None,
    }
  }

  /// Whether it is given to a texture whose loads were asked for, so one is asked for again where its file changes.
  pub(super) fn is_resident(&self) -> bool {
    self.source.is_some() && self.state != RenderTextureState::NotResident
  }
}
