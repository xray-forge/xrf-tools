use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{PoisonError, RwLock};

use xrf_collections::HashMap;

use crate::param::bind_group_key::BindGroupKey;
use crate::param::pass_binding::PassBinding;
use crate::param::pass_parameters::PassParameters;
use crate::param::pass_resources::PassResources;

/// The layouts of pass parameters, one per struct, and the bind groups made from them, kept across frames by the
/// identity of what they bind; a group unused for longer than the cache's patience is dropped.
///
/// Passes recording a frame look groups up under a read lock by a hash of their bindings, so a group found clones
/// nothing from them (such as a bindless array's every view).
pub struct BindGroupCache {
  layouts: RwLock<HashMap<&'static str, wgpu::BindGroupLayout>>,
  /// Groups by `BindGroupKey::hash_of`, those sharing a hash together.
  groups: RwLock<HashMap<u64, Vec<CachedGroup>>>,
  frame: AtomicU64,
  max_idle_frames: u64,
}

/// A cached bind group, its key, and the last frame that bound it, atomic so a found group is marked under the read
/// lock.
struct CachedGroup {
  key: BindGroupKey,
  group: wgpu::BindGroup,
  last_frame: AtomicU64,
}

impl Default for BindGroupCache {
  fn default() -> Self {
    Self::new()
  }
}

impl BindGroupCache {
  /// Frames an unused bind group is kept for before it is dropped: past the longest a pass recurs at, so a pass run
  /// every so many frames finds its group again rather than making it on the frame it runs. Longer than the transient
  /// pool's, as a group is small; it keeps what it binds alive no longer than this.
  pub const MAX_IDLE_FRAMES: u64 = 120;

  pub fn new() -> Self {
    Self {
      layouts: RwLock::new(HashMap::new()),
      groups: RwLock::new(HashMap::new()),
      frame: AtomicU64::new(0),
      max_idle_frames: Self::MAX_IDLE_FRAMES,
    }
  }

  pub fn with_max_idle_frames(mut self, frames: u64) -> Self {
    self.max_idle_frames = frames;
    self
  }

  pub fn get_bind_group_count(&self) -> usize {
    self
      .groups
      .read()
      .unwrap_or_else(PoisonError::into_inner)
      .values()
      .map(Vec::len)
      .sum()
  }

  /// The layout of `P`'s bind group, made once; a pipeline built for `P` takes this one, so its bind groups match.
  pub fn get_layout<P: PassParameters>(&self, device: &wgpu::Device) -> wgpu::BindGroupLayout {
    if let Some(layout) = self
      .layouts
      .read()
      .unwrap_or_else(PoisonError::into_inner)
      .get(P::LAYOUT_KEY)
    {
      return layout.clone();
    }

    self
      .layouts
      .write()
      .unwrap_or_else(PoisonError::into_inner)
      .entry(P::LAYOUT_KEY)
      .or_insert_with(|| P::create_layout(device))
      .clone()
  }

  /// The bind group binding what `parameters` name this frame: the cached one where it binds the same resources.
  pub fn get_bind_group<'r, P: PassParameters>(
    &self,
    device: &wgpu::Device,
    parameters: &'r P,
    resources: &dyn PassResources<'r>,
  ) -> wgpu::BindGroup {
    let layout: wgpu::BindGroupLayout = self.get_layout::<P>(device);
    let bindings: Vec<PassBinding<'r>> = parameters.list_bindings(resources);
    let hash: u64 = BindGroupKey::hash_of(&layout, &bindings);
    let frame: u64 = self.frame.load(Ordering::Relaxed);

    if let Some(cached) = Self::find(
      self.groups.read().unwrap_or_else(PoisonError::into_inner).get(&hash),
      &layout,
      &bindings,
    ) {
      cached.last_frame.store(frame, Ordering::Relaxed);

      return cached.group.clone();
    }

    let mut groups = self.groups.write().unwrap_or_else(PoisonError::into_inner);
    let bucket: &mut Vec<CachedGroup> = groups.entry(hash).or_default();

    // Another recorder may have made it between the locks.
    if let Some(cached) = bucket.iter_mut().find(|cached| cached.key.is_of(&layout, &bindings)) {
      *cached.last_frame.get_mut() = frame;

      return cached.group.clone();
    }

    let group: wgpu::BindGroup = {
      let entries: Vec<wgpu::BindGroupEntry<'_>> = bindings
        .iter()
        .zip(P::list_binding_indices())
        .map(|(binding, index)| wgpu::BindGroupEntry {
          binding: index,
          resource: match binding {
            PassBinding::Buffer(buffer) => buffer.as_entire_binding(),
            PassBinding::BufferRange { buffer, offset, size } => wgpu::BindingResource::Buffer(wgpu::BufferBinding {
              buffer,
              offset: *offset,
              size: wgpu::BufferSize::new(*size),
            }),
            PassBinding::TextureView(view) => wgpu::BindingResource::TextureView(view),
            PassBinding::TextureViewArray(views) => wgpu::BindingResource::TextureViewArray(views),
            PassBinding::Sampler(sampler) => wgpu::BindingResource::Sampler(sampler),
            PassBinding::AccelerationStructure(structure) => structure.tlas.as_binding(),
          },
        })
        .collect();

      device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(P::LAYOUT_KEY),
        layout: &layout,
        entries: &entries,
      })
    };

    bucket.push(CachedGroup {
      key: BindGroupKey::new(&layout, &bindings),
      group: group.clone(),
      last_frame: AtomicU64::new(frame),
    });

    group
  }

  fn find<'a>(
    bucket: Option<&'a Vec<CachedGroup>>,
    layout: &wgpu::BindGroupLayout,
    bindings: &[PassBinding<'_>],
  ) -> Option<&'a CachedGroup> {
    bucket?.iter().find(|cached| cached.key.is_of(layout, bindings))
  }

  /// Drops every bind group but keeps the layouts, for a renderer drawing no frames.
  pub(crate) fn clear_groups(&self) {
    self.groups.write().unwrap_or_else(PoisonError::into_inner).clear();
  }

  /// Drops the bind groups the current frame did not bind, keeping the layouts.
  pub(crate) fn forget_unused(&self) {
    let frame: u64 = self.frame.load(Ordering::Relaxed);

    self.retain(|last_frame| last_frame == frame);
  }

  /// Keeps the groups whose last frame `is_kept` passes, dropping emptied buckets.
  fn retain(&self, is_kept: impl Fn(u64) -> bool) {
    self
      .groups
      .write()
      .unwrap_or_else(PoisonError::into_inner)
      .retain(|_, bucket| {
        bucket.retain_mut(|cached| is_kept(*cached.last_frame.get_mut()));

        !bucket.is_empty()
      });
  }

  /// Starts a frame: drops the bind groups the frames before it left unused for too long.
  pub(crate) fn begin_frame(&self) {
    let frame: u64 = self.frame.fetch_add(1, Ordering::Relaxed) + 1;
    let patience: u64 = self.max_idle_frames;

    self.retain(|last_frame| frame - last_frame <= patience);
  }
}
