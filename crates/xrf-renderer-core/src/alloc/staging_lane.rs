use bytemuck::NoUninit;

/// Elements of one size to stage (`UploadContext::stage_lanes`), one after another in `bytes`.
#[derive(Clone, Copy, Debug)]
pub struct StagingLane<'a> {
  pub bytes: &'a [u8],
  /// Bytes of an element.
  pub size: u64,
  /// Bytes from one staged element to the next, at least `size` and a multiple of four.
  pub stride: u64,
}

impl<'a> StagingLane<'a> {
  /// Creates a lane whose elements are each one of `items`.
  pub fn new<T: NoUninit>(items: &'a [T]) -> Self {
    let size: u64 = size_of::<T>() as u64;

    Self {
      bytes: bytemuck::cast_slice(items),
      size,
      stride: size,
    }
  }

  /// Returns the number of whole elements.
  pub(super) fn count(&self) -> u64 {
    self.bytes.len() as u64 / self.size
  }

  /// Writes `count` elements from element `first` to the start of `target`, each at its stride.
  pub(super) fn write(&self, first: u64, count: u64, mut target: wgpu::WriteOnly<'_, [u8]>) {
    let [size, stride, start, end]: [usize; 4] =
      [self.size, self.stride, first * self.size, (first + count) * self.size].map(|bytes| bytes as usize);
    let elements: &[u8] = &self.bytes[start..end];

    if size == stride {
      target.copy_from_slice(elements);

      return;
    }

    for (index, element) in elements.chunks_exact(size).enumerate() {
      target
        .slice(index * stride..index * stride + size)
        .copy_from_slice(element);
    }
  }
}
