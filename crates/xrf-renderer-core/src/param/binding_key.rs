use crate::param::pass_binding::PassBinding;

/// Identity of the resource behind one binding of a cached bind group.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum BindingKey {
  /// Buffer, with the offset and size of a bound range.
  Buffer(wgpu::Buffer, Option<(u64, u64)>),
  TextureView(wgpu::TextureView),
  TextureViewArray(Vec<wgpu::TextureView>),
  Sampler(wgpu::Sampler),
  /// Key the acceleration structure was created with.
  AccelerationStructure(u64),
}

impl BindingKey {
  /// Returns whether `binding` has the same resources and the same range.
  pub(crate) fn is_of(&self, binding: &PassBinding<'_>) -> bool {
    match (self, binding) {
      (Self::Buffer(buffer, None), PassBinding::Buffer(other)) => buffer == *other,
      (
        Self::Buffer(buffer, Some(range)),
        PassBinding::BufferRange {
          buffer: other,
          offset,
          size,
        },
      ) => buffer == *other && *range == (*offset, *size),
      (Self::TextureView(view), PassBinding::TextureView(other)) => view == *other,
      (Self::TextureViewArray(views), PassBinding::TextureViewArray(others)) => {
        views.len() == others.len() && views.iter().zip(others).all(|(view, other)| view == *other)
      }
      (Self::Sampler(sampler), PassBinding::Sampler(other)) => sampler == *other,
      (Self::AccelerationStructure(key), PassBinding::AccelerationStructure(structure)) => *key == structure.key,
      _ => false,
    }
  }
}

impl From<&PassBinding<'_>> for BindingKey {
  fn from(binding: &PassBinding<'_>) -> Self {
    match binding {
      PassBinding::Buffer(buffer) => Self::Buffer((*buffer).clone(), None),
      PassBinding::BufferRange { buffer, offset, size } => Self::Buffer((*buffer).clone(), Some((*offset, *size))),
      PassBinding::TextureView(view) => Self::TextureView((*view).clone()),
      PassBinding::TextureViewArray(views) => {
        Self::TextureViewArray(views.iter().map(|view| (*view).clone()).collect())
      }
      PassBinding::Sampler(sampler) => Self::Sampler((*sampler).clone()),
      PassBinding::AccelerationStructure(structure) => Self::AccelerationStructure(structure.key),
    }
  }
}
