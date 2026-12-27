use xrf_error::{XrfError, XrfResult};

/// Creates buffers with their contents, without the panic of wgpu's `create_buffer_init` on a lost device or one out of
/// memory.
pub struct BufferInit;

impl BufferInit {
  /// Creates a buffer holding `descriptor`'s contents, padded with zeros to whole four-byte words.
  ///
  /// A buffer the GPU cannot make is returned invalid, as `create_buffer` does: the error goes to the device's error
  /// scopes or handler, and draws using the buffer draw nothing.
  pub fn create(device: &wgpu::Device, descriptor: &wgpu::util::BufferInitDescriptor<'_>) -> wgpu::Buffer {
    Self::create_filled(device, descriptor).0
  }

  /// Creates a buffer as [`Self::create`] does, but returns a failure instead of an invalid buffer.
  ///
  /// # Errors
  ///
  /// Returns an error when the device is lost or cannot make the buffer.
  pub fn try_create(
    device: &wgpu::Device,
    descriptor: &wgpu::util::BufferInitDescriptor<'_>,
  ) -> XrfResult<wgpu::Buffer> {
    let (buffer, filled) = Self::create_filled(device, descriptor);

    Self::check(buffer, filled, descriptor.label.unwrap_or_default())
  }

  /// Creates a buffer holding `descriptor`'s contents, and returns whether they could be written.
  fn create_filled(
    device: &wgpu::Device,
    descriptor: &wgpu::util::BufferInitDescriptor<'_>,
  ) -> (wgpu::Buffer, Result<(), wgpu::MapRangeError>) {
    let contents: &[u8] = descriptor.contents;
    let buffer: wgpu::Buffer = Self::create_mapped(
      device,
      descriptor.label,
      (contents.len() as u64).next_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT),
      descriptor.usage,
    );

    // An empty buffer has nothing to map.
    let filled: Result<(), wgpu::MapRangeError> = if contents.is_empty() {
      Ok(())
    } else {
      Self::fill(&buffer, buffer.size(), |mapped| {
        mapped.slice(..contents.len()).copy_from_slice(contents);
      })
    };

    (buffer, filled)
  }

  /// Returns `buffer` when it could be filled, which fails only when the GPU could not make it.
  pub(super) fn check(
    buffer: wgpu::Buffer,
    filled: Result<(), wgpu::MapRangeError>,
    label: &str,
  ) -> XrfResult<wgpu::Buffer> {
    match filled {
      Ok(()) => Ok(buffer),
      Err(_) => Err(XrfError::internal(format!(
        "The GPU could not make the {} bytes of '{label}'",
        buffer.size()
      ))),
    }
  }

  /// Creates a buffer mapped for `fill`.
  pub(super) fn create_mapped(
    device: &wgpu::Device,
    label: Option<&str>,
    size: u64,
    usage: wgpu::BufferUsages,
  ) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
      label,
      size,
      usage,
      mapped_at_creation: true,
    })
  }

  /// Writes the first `size` bytes of a mapped buffer and unmaps it.
  pub(super) fn fill(
    buffer: &wgpu::Buffer,
    size: u64,
    fill: impl FnOnce(&mut wgpu::BufferViewMut),
  ) -> Result<(), wgpu::MapRangeError> {
    // The mapped view must be dropped before the buffer is unmapped.
    let filled: Result<(), wgpu::MapRangeError> =
      buffer.get_mapped_range_mut(..size).map(|mut mapped| fill(&mut mapped));

    buffer.unmap();

    filled
  }
}
