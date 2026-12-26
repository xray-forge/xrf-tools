use crate::graph::access::{GraphBufferAccess, GraphTextureAccess};
use crate::graph::graph_owner::GraphOwner;
use crate::graph::record::graph_pass_work::GraphPassWork;
use crate::graph::resource::{GraphBuffer, GraphTexture};

/// Declared pass: its name, encode group, owner, accesses and recording.
pub(crate) struct GraphPass<'a> {
  pub name: &'static str,
  pub group: usize,
  /// Owner by which the timer sums its cost.
  pub owner: GraphOwner,
  pub textures: Vec<(GraphTexture, GraphTextureAccess)>,
  pub buffers: Vec<(GraphBuffer, GraphBufferAccess)>,
  /// Whether it survives culling regardless of readers, for an effect the graph cannot see, such as a readback.
  pub is_kept: bool,
  /// Tags for the graph's report, ignored by the graph.
  pub tags: Vec<&'static str>,
  pub work: GraphPassWork<'a>,
}

impl GraphPass<'_> {
  /// Lists the textures it reads: read accesses, and attachments it loads rather than clears.
  pub(crate) fn list_texture_reads(&self) -> impl Iterator<Item = GraphTexture> + '_ {
    let accessed = self
      .textures
      .iter()
      .filter(|(_, access)| access.is_read())
      .map(|(texture, _)| *texture);
    let colors = self
      .work
      .get_colors()
      .iter()
      .filter(|color| matches!(color.load, wgpu::LoadOp::Load))
      .map(|color| color.target.texture);
    let depth = self
      .work
      .get_depth()
      .filter(|depth| depth.is_read_only || matches!(depth.load, wgpu::LoadOp::Load))
      .map(|depth| depth.target.texture);

    accessed.chain(colors).chain(depth)
  }

  /// Lists the textures it writes: write accesses, and every attachment except a read-only depth.
  pub(crate) fn list_texture_writes(&self) -> impl Iterator<Item = GraphTexture> + '_ {
    let accessed = self
      .textures
      .iter()
      .filter(|(_, access)| access.is_write())
      .map(|(texture, _)| *texture);
    let colors = self.work.get_colors().iter().map(|color| color.target.texture);
    let depth = self
      .work
      .get_depth()
      .filter(|depth| !depth.is_read_only)
      .map(|depth| depth.target.texture);

    accessed.chain(colors).chain(depth)
  }

  pub(crate) fn list_buffer_reads(&self) -> impl Iterator<Item = GraphBuffer> + '_ {
    self
      .buffers
      .iter()
      .filter(|(_, access)| access.is_read())
      .map(|(buffer, _)| *buffer)
  }

  pub(crate) fn list_buffer_writes(&self) -> impl Iterator<Item = GraphBuffer> + '_ {
    self
      .buffers
      .iter()
      .filter(|(_, access)| access.is_write())
      .map(|(buffer, _)| *buffer)
  }

  /// Lists every texture it uses, accessed or drawn into.
  pub(crate) fn list_textures(&self) -> impl Iterator<Item = GraphTexture> + '_ {
    self
      .textures
      .iter()
      .map(|(texture, _)| *texture)
      .chain(self.work.list_targets().map(|target| target.texture))
  }

  pub(crate) fn list_buffers(&self) -> impl Iterator<Item = GraphBuffer> + '_ {
    self.buffers.iter().map(|(buffer, _)| *buffer)
  }
}
