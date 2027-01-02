use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use xrf_material::MaterialNormalMap;
use xrf_renderer_contract::{RenderAssetSource, RenderTextureQuality, RenderTextureState};
use xrf_streaming::LoadWorkers;

use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_cache::texture_request::TextureRequest;
use crate::scene::texture::texture_mip_chain::TextureMipChain;
use crate::scene::texture::texture_mip_policy::TextureMipPolicy;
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
  /// Normal map that a height is derived from when it has no file of its own (`TextureRequest::normal_map`).
  pub(super) normal_map: Option<MaterialNormalMap>,
  /// Policy for the mips that stay on the GPU: the greatest of its requests.
  pub(super) policy: TextureMipPolicy,
  /// Size the views need of it, while it is streamed.
  pub(super) streamed_size: u32,
  /// Maximum size of its last load.
  pub(super) max_size: u32,
  /// Mip chain of its file; `None` before it is uploaded and for a sequence.
  pub(super) chain: Option<TextureMipChain>,
  /// Whether its texture is being loaded again only for other mips.
  pub(super) is_changing_mips: bool,
  /// Whether its last load for other mips failed.
  pub(super) has_failed_mips: bool,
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
      normal_map: None,
      policy: TextureMipPolicy::Limited,
      streamed_size: 0,
      max_size: 0,
      chain: None,
      is_changing_mips: false,
      has_failed_mips: false,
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

  /// Creates a slot for a requested texture still to be loaded, showing its role's `neutral`.
  pub(super) fn new_loading(
    TextureRequest {
      reference,
      role,
      normal_map,
      policy,
      source,
    }: TextureRequest<'_>,
    scope: &str,
    neutral: wgpu::TextureView,
    generation: Arc<AtomicU32>,
  ) -> Self {
    Self {
      state: RenderTextureState::Loading,
      reference: reference.to_owned(),
      scope: scope.to_owned(),
      role,
      normal_map: normal_map.cloned(),
      policy,
      streamed_size: TextureCache::MIN_STREAMED_SIZE,
      source: Some(Arc::clone(source)),
      ..Self::new_free(neutral, generation)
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

  /// Chooses the resident mips again, after others could not be loaded.
  pub(super) fn keep_mips(&mut self) {
    self.has_failed_mips = true;

    if let Some(chain) = self.chain {
      self.choose_size(chain.get_size(chain.first_mip));
    }
  }

  /// Counts the mips it kept past the size asked for as chosen: those a first read found its views need
  /// (`StreamedTextureRead`), or a file without smaller ones.
  pub(super) fn adopt_mips(&mut self) {
    if let Some(chain) = self.chain
      && chain.get_size(chain.first_mip) > self.max_size
    {
      self.choose_size(chain.get_size(chain.first_mip));
    }
  }

  fn choose_size(&mut self, size: u32) {
    self.max_size = size;
    self.streamed_size = size;
  }

  /// Streams it from the mips it was last loaded with, not from the least a streamed texture starts at.
  pub(super) fn start_streaming(&mut self) {
    self.streamed_size = self.max_size.max(TextureCache::MIN_STREAMED_SIZE);
  }

  /// Returns the source's own texture quality, or `None` where the renderer's applies.
  pub(super) fn get_own_quality(&self) -> Option<RenderTextureQuality> {
    self.source.as_ref().and_then(|source| source.get_texture_quality())
  }

  /// Returns whether the slot has a texture whose load was requested, so a changed file must be loaded again.
  pub(super) fn is_resident(&self) -> bool {
    self.source.is_some() && self.state != RenderTextureState::NotResident
  }
}
