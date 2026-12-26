use xrf_renderer_core::{GraphBuffer, GraphBufferAccess, RasterContext, RasterPassBuilder};

/// Draw arguments of the clusters the camera's cull keeps, for a pass that draws them again: the early phase's, and the
/// late phase's where occlusion culls.
#[derive(Clone, Copy)]
pub(crate) struct StaticDrawArgs {
  early: GraphBuffer,
  late: Option<GraphBuffer>,
}

impl StaticDrawArgs {
  pub(crate) fn new(early: GraphBuffer, late: Option<GraphBuffer>) -> Self {
    Self { early, late }
  }

  pub(crate) fn get_early(self) -> GraphBuffer {
    self.early
  }

  /// Returns the late phase's arguments, or `None` where only the early phase culls.
  pub(crate) fn get_late(self) -> Option<GraphBuffer> {
    self.late
  }

  fn list(self) -> impl Iterator<Item = GraphBuffer> {
    std::iter::once(self.early).chain(self.late)
  }

  /// Declares the arguments on a pass that draws from them.
  pub(crate) fn declare<'g, 'a>(self, builder: RasterPassBuilder<'g, 'a>) -> RasterPassBuilder<'g, 'a> {
    self.list().fold(builder, |builder, args| {
      builder.buffer(args, GraphBufferAccess::Indirect)
    })
  }

  /// Returns the buffers in draw order, for a pass that declared them.
  pub(crate) fn resolve<'c>(self, context: &RasterContext<'c>) -> Vec<&'c wgpu::Buffer> {
    self.list().map(|args| context.get_buffer(args)).collect()
  }
}
