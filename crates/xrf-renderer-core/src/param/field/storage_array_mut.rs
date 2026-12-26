use std::marker::PhantomData;

use crate::graph::GraphBuffer;
use crate::param::field::storage_field::StorageField;
use crate::shader::ShaderType;

/// Graph buffer, or a byte range of one, that a pass reads and writes as an array of `T`.
pub struct StorageArrayMut<T: ShaderType> {
  buffer: GraphBuffer,
  range: Option<(u64, u64)>,
  element: PhantomData<T>,
}

impl<T: ShaderType> StorageArrayMut<T> {
  pub fn new(buffer: GraphBuffer) -> Self {
    Self {
      buffer,
      range: None,
      element: PhantomData,
    }
  }

  /// Binds `size` bytes from `offset`, a multiple of the device's storage offset alignment.
  pub fn new_range(buffer: GraphBuffer, offset: u64, size: u64) -> Self {
    Self {
      buffer,
      range: Some((offset, size)),
      element: PhantomData,
    }
  }
}

impl<T: ShaderType> Clone for StorageArrayMut<T> {
  fn clone(&self) -> Self {
    *self
  }
}

impl<T: ShaderType> Copy for StorageArrayMut<T> {}

impl<T: ShaderType> StorageField for StorageArrayMut<T> {
  type Element = T;
  const IS_WRITABLE: bool = true;

  fn get_buffer(&self) -> GraphBuffer {
    self.buffer
  }

  fn get_range(&self) -> Option<(u64, u64)> {
    self.range
  }
}
