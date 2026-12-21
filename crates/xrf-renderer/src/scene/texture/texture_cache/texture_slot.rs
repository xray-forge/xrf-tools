use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use xrf_renderer_contract::{RenderAssetSource, RenderTextureState};
use xrf_streaming::LoadWorkers;

use crate::scene::texture::texture_role::TextureRole;

/// One slot of the bindless array: the texture it was given to, and what it shows of it.
pub(super) struct TextureSlot {
  /// What the array binds: its texture once up, and until then, or where it cannot be had, what stands in for it.
  pub(super) view: wgpu::TextureView,
  pub(super) state: RenderTextureState,
  /// Empty for the missing texture's slot and for a freed one.
  pub(super) reference: String,
  /// The scope it is kept under, as its source stated it when it was given out; empty with no reference.
  pub(super) scope: String,
  /// What it is sampled as, which decides what stands in for it.
  pub(super) role: TextureRole,
  /// Whether it holds an uploaded distortion map with no blue.
  pub(super) is_blue_free: bool,
  /// Where its texture is read from, in whose scope its reference resolves; `None` for the missing texture's slot and
  /// for a freed one.
  pub(super) source: Option<Arc<dyn RenderAssetSource>>,
  /// Bumped each time it is freed or loaded again, so a load asked for its last texture is neither started nor uploaded
  /// into its next; shared with its loads on the loader threads.
  pub(super) generation: Arc<AtomicU32>,
  /// The workers its last load went under, whose priority it runs at; none before its first.
  pub(super) loader: Option<LoadWorkers>,
  /// The stamp of the file it was last read from, none where it has none.
  pub(super) stamp: Option<u64>,
  /// Bytes its texture holds on the GPU; none while something stands in for it.
  pub(super) bytes: u64,
  /// The sweep that first found no scene sampling it, which keeps it released for a texture asked again; none while
  /// sampled.
  pub(super) released: Option<u64>,
}

impl TextureSlot {
  /// A slot given to no texture, showing the `missing` one.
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
    }
  }

  /// A slot given to a texture still to be loaded, its role's `neutral` standing in.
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
    }
  }

  /// The generation its loads are asked under now.
  pub(super) fn get_generation(&self) -> u32 {
    self.generation.load(Ordering::Acquire)
  }

  /// Lets go of every load asked of it so far.
  pub(super) fn drop_loads(&self) {
    self.generation.fetch_add(1, Ordering::AcqRel);
  }

  /// How coarsely its source has it load, `None` where the renderer says.
  pub(super) fn get_own_lod(&self) -> Option<u32> {
    self.source.as_ref().and_then(|source| source.get_texture_lod())
  }

  /// Whether it is given to a texture whose loads were asked for, so one is asked for again where its file changes.
  pub(super) fn is_resident(&self) -> bool {
    self.source.is_some() && self.state != RenderTextureState::NotResident
  }
}
