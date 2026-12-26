/// Location of a draw's indirect arguments: their buffer and the byte offset in it.
#[derive(Clone, Copy)]
pub(crate) struct IndirectArgs<'a> {
  pub buffer: &'a wgpu::Buffer,
  pub offset: u64,
}

impl<'a> IndirectArgs<'a> {
  /// Creates the location of the arguments at the start of `buffer`.
  pub(crate) fn of(buffer: &'a wgpu::Buffer) -> Self {
    Self { buffer, offset: 0 }
  }
}
