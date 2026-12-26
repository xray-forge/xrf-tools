use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{PoisonError, RwLock};

use xrf_collections::HashMap;

use crate::param::bind_group_key::BindGroupKey;
use crate::param::pass_binding::PassBinding;
use crate::param::pass_parameters::PassParameters;
use crate::param::pass_resources::PassResources;

/// Layouts of pass parameters, one per struct, and their bind groups, kept across frames by the identity of the
/// resources they bind.
///
/// A pooled transient therefore finds the same bind group every frame. A group unused for longer than the idle limit is
/// dropped.
///
/// Passes recording in parallel look groups up under a read lock by a hash of their bindings, so a hit clones none of
/// them, such as every view of a bindless array.
pub struct BindGroupCache {
  layouts: RwLock<HashMap<&'static str, wgpu::BindGroupLayout>>,
  /// Groups by `BindGroupKey::hash_of`; groups with the same hash share a bucket.
  groups: RwLock<HashMap<u64, Vec<CachedGroup>>>,
  frame: AtomicU64,
  max_idle_frames: u64,
}

/// Cached bind group and the last frame that bound it, atomic so a hit is marked under the read lock.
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
  /// Frames an unused bind group is kept.
  ///
  /// This is longer than any pass's repeat interval, so a pass run every few frames finds its group again. It exceeds
  /// [`TransientPool::MAX_IDLE_FRAMES`](crate::TransientPool::MAX_IDLE_FRAMES) because a group is small, though it
  /// keeps its resources alive as long.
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

  /// Returns the layout of `P`'s bind group, created once; pipelines for `P` use it so their bind groups match.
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

  /// Returns the bind group for `parameters` this frame, reusing the cached one that binds the same resources.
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

    // Another recorder may have created it between the locks.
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

  /// Drops every bind group but keeps the layouts, for a renderer that draws no frames.
  pub(crate) fn clear_groups(&self) {
    self.groups.write().unwrap_or_else(PoisonError::into_inner).clear();
  }

  /// Drops the bind groups the current frame did not bind, keeping the layouts.
  pub(crate) fn forget_unused(&self) {
    let frame: u64 = self.frame.load(Ordering::Relaxed);

    self.retain(|last_frame| last_frame == frame);
  }

  /// Keeps the groups whose last frame satisfies `is_kept`, dropping emptied buckets.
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

  /// Starts a frame, dropping the bind groups unused for too long.
  pub(crate) fn begin_frame(&self) {
    let frame: u64 = self.frame.fetch_add(1, Ordering::Relaxed) + 1;
    let patience: u64 = self.max_idle_frames;

    self.retain(|last_frame| frame - last_frame <= patience);
  }
}
