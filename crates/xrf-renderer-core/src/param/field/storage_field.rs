use crate::graph::{GraphBuffer, GraphBufferAccess};
use crate::param::pass_binding::PassBinding;
use crate::param::pass_resources::PassResources;
use crate::shader::ShaderType;

/// Parameter field bound as a storage buffer, holding an array of `Element` or a single one.
pub trait StorageField {
  type Element: ShaderType;
  const IS_WRITABLE: bool;
  /// Whether WGSL declares it as `array<Element>` rather than one `Element`.
  const IS_ARRAY: bool = true;

  fn get_buffer(&self) -> GraphBuffer;

  /// Returns the bound byte range as offset and size, or `None` for the whole buffer.
  fn get_range(&self) -> Option<(u64, u64)> {
    None
  }

  fn get_access(&self) -> GraphBufferAccess {
    if Self::IS_WRITABLE {
      GraphBufferAccess::StorageReadWrite
    } else {
      GraphBufferAccess::StorageRead
    }
  }

  fn get_binding<'r>(&self, resources: &dyn PassResources<'r>) -> PassBinding<'r> {
    let buffer: &'r wgpu::Buffer = resources.get_buffer(self.get_buffer());

    match self.get_range() {
      Some((offset, size)) => PassBinding::BufferRange { buffer, offset, size },
      None => PassBinding::Buffer(buffer),
    }
  }
}
