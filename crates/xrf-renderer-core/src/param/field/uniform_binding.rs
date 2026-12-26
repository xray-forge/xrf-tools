use std::marker::PhantomData;

use crate::alloc::UploadSlice;
use crate::graph::GraphBuffer;
use crate::param::field::uniform_field::UniformField;
use crate::param::field::uniform_source::UniformSource;
use crate::param::pass_binding::PassBinding;
use crate::param::pass_resources::PassResources;
use crate::shader::ShaderType;

/// Uniform `T` of a pass: a value pushed to the upload ring this frame, or one held by a graph buffer.
///
/// A ring value binds the ring's buffer once and its position as a dynamic offset, so one bind group serves every
/// frame.
pub struct UniformBinding<T: ShaderType> {
  source: UniformSource,
  value: PhantomData<fn() -> T>,
}

impl<T: ShaderType> UniformBinding<T> {
  /// Binds the value at `slice` of the upload ring.
  ///
  /// The ring's buffer is resolved when the pass binds it, after the flush, so a grown ring is never bound stale.
  pub fn new(slice: UploadSlice) -> Self {
    Self {
      source: UniformSource::Upload(slice),
      value: PhantomData,
    }
  }

  /// Binds the value at the start of `buffer`, which the graph records as a read, so a pass writing it runs first.
  ///
  /// The layout of `T` must be valid for a uniform buffer.
  pub fn from_buffer(buffer: GraphBuffer) -> Self {
    Self {
      source: UniformSource::Buffer(buffer),
      value: PhantomData,
    }
  }
}

impl<T: ShaderType> Clone for UniformBinding<T> {
  fn clone(&self) -> Self {
    *self
  }
}

impl<T: ShaderType> Copy for UniformBinding<T> {}

impl<T: ShaderType> UniformField for UniformBinding<T> {
  type Value = T;

  fn get_binding<'r>(&'r self, resources: &dyn PassResources<'r>) -> PassBinding<'r> {
    PassBinding::BufferRange {
      buffer: match self.source {
        UniformSource::Upload(_) => resources.get_upload_buffer(),
        UniformSource::Buffer(buffer) => resources.get_buffer(buffer),
      },
      offset: 0,
      size: T::SIZE,
    }
  }

  fn get_dynamic_offset(&self) -> u32 {
    match self.source {
      UniformSource::Upload(slice) => slice.offset,
      UniformSource::Buffer(_) => 0,
    }
  }

  fn get_graph_buffer(&self) -> Option<GraphBuffer> {
    match self.source {
      UniformSource::Upload(_) => None,
      UniformSource::Buffer(buffer) => Some(buffer),
    }
  }
}
