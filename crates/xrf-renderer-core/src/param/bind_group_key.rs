use std::hash::{Hash, Hasher};

use xrf_hash::FxHasher;

use crate::param::binding_key::BindingKey;
use crate::param::pass_binding::PassBinding;

/// What a cached bind group binds: its layout and each binding's resources by identity.
///
/// A lookup reads a frame's bindings directly through `hash_of` and `is_of`; the key is made only for a new group.
#[derive(Debug)]
pub(crate) struct BindGroupKey {
  pub layout: wgpu::BindGroupLayout,
  pub bindings: Vec<BindingKey>,
}

impl BindGroupKey {
  /// The key of a group binding `bindings` by `layout`, holding each resource.
  pub(crate) fn new(layout: &wgpu::BindGroupLayout, bindings: &[PassBinding<'_>]) -> Self {
    Self {
      layout: layout.clone(),
      bindings: bindings.iter().map(BindingKey::from).collect(),
    }
  }

  /// The hash a group binding `bindings` by `layout` is cached under: each resource's identity, and a range's offset
  /// and size.
  pub(crate) fn hash_of(layout: &wgpu::BindGroupLayout, bindings: &[PassBinding<'_>]) -> u64 {
    let mut hasher: FxHasher = FxHasher::default();

    layout.hash(&mut hasher);

    for binding in bindings {
      match binding {
        PassBinding::Buffer(buffer) => (0u8, *buffer).hash(&mut hasher),
        PassBinding::BufferRange { buffer, offset, size } => (1u8, *buffer, offset, size).hash(&mut hasher),
        PassBinding::TextureView(view) => (2u8, *view).hash(&mut hasher),
        PassBinding::TextureViewArray(views) => (3u8, views).hash(&mut hasher),
        PassBinding::Sampler(sampler) => (4u8, *sampler).hash(&mut hasher),
        PassBinding::AccelerationStructure(structure) => (5u8, structure.key).hash(&mut hasher),
      }
    }

    hasher.finish()
  }

  /// Whether it is the key of a group binding `bindings` by `layout`.
  pub(crate) fn is_of(&self, layout: &wgpu::BindGroupLayout, bindings: &[PassBinding<'_>]) -> bool {
    self.layout == *layout
      && self.bindings.len() == bindings.len()
      && self
        .bindings
        .iter()
        .zip(bindings)
        .all(|(key, binding)| key.is_of(binding))
  }
}
