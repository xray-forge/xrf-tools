use std::marker::PhantomData;

use crate::alloc::UploadSlice;
use crate::graph::GraphBuffer;
use crate::param::field::uniform_field::UniformField;
use crate::param::field::uniform_source::UniformSource;
use crate::param::pass_binding::PassBinding;
use crate::param::pass_resources::PassResources;
use crate::shader::ShaderType;

/// One `T` a pass reads as a uniform: a value pushed to the graph runtime's upload ring this frame, or one an earlier
/// pass of the graph wrote into a buffer. A parameter struct holds either alike.
pub struct UniformBinding<T: ShaderType> {
  source: UniformSource,
  value: PhantomData<fn() -> T>,
}

impl<T: ShaderType> UniformBinding<T> {
  /// The value at `slice` of the ring's buffer, which is resolved when the pass binds it, after the ring is flushed.
  pub fn new(slice: UploadSlice) -> Self {
    Self {
      source: UniformSource::Upload(slice),
      value: PhantomData,
    }
  }

  /// The value at the head of `buffer`, which the graph sees every pass binding it read: one a pass of the graph writes
  /// it for runs after that pass. `T`'s layout must be one a uniform takes, as every value a ring holds has.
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
