use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use xrf_renderer_contract::{RenderAssetSource, RenderTextureState};
use xrf_streaming::LoadWorkers;

use crate::scene::texture::texture_role::TextureRole;

/// Slot of the bindless array: its texture and what it shows.
pub(super) struct TextureSlot {
  /// View bound in the array: the texture once uploaded, else a placeholder.
  pub(super) view: wgpu::TextureView,
  pub(super) state: RenderTextureState,
  /// Empty for the missing texture's slot and for a freed one.
  pub(super) reference: String,
  /// Scope that keys the slot, from its source at the first request; empty without a reference.
  pub(super) scope: String,
  /// Role, which decides its placeholder.
  pub(super) role: TextureRole,
  /// Whether it holds an uploaded distortion map without blue.
  pub(super) is_blue_free: bool,
  /// Source that reads the texture; `None` for the missing texture's slot and for a freed one.
  pub(super) source: Option<Arc<dyn RenderAssetSource>>,
  /// Counter raised each time the slot is freed or loaded again, shared with its loads, so an outdated load is neither
  /// started nor uploaded.
  pub(super) generation: Arc<AtomicU32>,
  /// Workers of its last load, which set its priority; `None` before the first.
  pub(super) loader: Option<LoadWorkers>,
  /// Stamp of the file it was last read from, if it has one.
  pub(super) stamp: Option<u64>,
  /// GPU bytes of its texture; zero while it shows a placeholder.
  pub(super) bytes: u64,
  /// Sweep that first found the slot unused, which keeps it released; `None` while it is sampled.
  pub(super) released: Option<u64>,
  /// Whether it is freed once unsampled, whatever room its pool has (`TextureCache::expire`).
  pub(super) is_expired: bool,
}

impl TextureSlot {
  /// Creates a slot without a texture, showing the `missing` one.
  pub(super) fn new_free(missing: wgpu::TextureView, generation: Arc<AtomicU32>) -> Self {
    Self {
      view: missing,
      state: RenderTextureState::Missing,
      reference: String::new(),
      scope: String::new(),
      role: TextureRole::Detail,
      is_blue_free: false,
      source: None,
      generation,
      loader: None,
      stamp: None,
      bytes: 0,
      released: None,
      is_expired: false,
    }
  }

  /// Creates a slot for a texture still to be loaded, showing its role's `neutral`.
  pub(super) fn new_loading(
    reference: &str,
    scope: &str,
    role: TextureRole,
    source: &Arc<dyn RenderAssetSource>,
    neutral: wgpu::TextureView,
    generation: Arc<AtomicU32>,
  ) -> Self {
    Self {
      view: neutral,
      state: RenderTextureState::Loading,
      reference: reference.to_owned(),
      scope: scope.to_owned(),
      role,
      is_blue_free: false,
      source: Some(Arc::clone(source)),
      generation,
      loader: None,
      stamp: None,
      bytes: 0,
      released: None,
      is_expired: false,
    }
  }

  /// Returns the generation for new loads.
  pub(super) fn get_generation(&self) -> u32 {
    self.generation.load(Ordering::Acquire)
  }

  /// Invalidates every load requested so far.
  pub(super) fn drop_loads(&self) {
    self.generation.fetch_add(1, Ordering::AcqRel);
  }

  /// Returns the source's own `texture_lod`, or `None` where the renderer's applies.
  pub(super) fn get_own_lod(&self) -> Option<u32> {
    self.source.as_ref().and_then(|source| source.get_texture_lod())
  }

  /// Returns whether the slot has a texture whose load was requested, so a changed file must be loaded again.
  pub(super) fn is_resident(&self) -> bool {
    self.source.is_some() && self.state != RenderTextureState::NotResident
  }
}
