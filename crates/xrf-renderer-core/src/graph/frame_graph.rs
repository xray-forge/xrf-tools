use xrf_error::XrfResult;

use crate::graph::builder::{ComputePassBuilder, EncoderPassBuilder, RasterPassBuilder};
use crate::graph::compile::{CompiledGraph, GraphCompileOptions, GraphCompiler};
use crate::graph::graph_owner::GraphOwner;
use crate::graph::record::{GraphBufferRecord, GraphPass, GraphTextureRecord};
use crate::graph::resource::{GraphBuffer, GraphBufferDescriptor, GraphTexture, GraphTextureDescriptor};

/// One frame's passes and resources, declared in the order they run.
///
/// A transient is made from the pool for the frame; an import is a resource from outside it, bound at execution.
/// Compiling culls passes with no effect, but never reorders the rest.
pub struct FrameGraph<'a> {
  pub(crate) textures: Vec<GraphTextureRecord>,
  pub(crate) buffers: Vec<GraphBufferRecord>,
  pub(crate) passes: Vec<GraphPass<'a>>,
  pub(crate) groups: Vec<&'static str>,
  /// Owner of the passes declared from now on, by which the timer sums their costs.
  pub(crate) owner: GraphOwner,
}

impl Default for FrameGraph<'_> {
  fn default() -> Self {
    Self::new()
  }
}

impl<'a> FrameGraph<'a> {
  /// Encode group of the passes declared before any `begin_group`.
  pub const DEFAULT_GROUP: &'static str = "frame";

  pub fn new() -> Self {
    Self {
      textures: Vec::new(),
      buffers: Vec::new(),
      passes: Vec::new(),
      groups: vec![Self::DEFAULT_GROUP],
      owner: GraphOwner::Frame,
    }
  }

  /// Declares a transient texture, made from the pool; its usage comes from the accesses declared.
  pub fn create_texture(&mut self, descriptor: GraphTextureDescriptor) -> GraphTexture {
    self.push_texture(descriptor, false)
  }

  /// Declares a texture from outside the frame, bound at execution; a pass writing it is never culled.
  pub fn import_texture(&mut self, descriptor: GraphTextureDescriptor) -> GraphTexture {
    self.push_texture(descriptor, true)
  }

  /// Declares a transient buffer, made from the pool; its usage comes from the accesses declared.
  pub fn create_buffer(&mut self, descriptor: GraphBufferDescriptor) -> GraphBuffer {
    self.push_buffer(descriptor, false)
  }

  /// Declares a buffer from outside the frame, bound at execution; a pass writing it is never culled.
  pub fn import_buffer(&mut self, descriptor: GraphBufferDescriptor) -> GraphBuffer {
    self.push_buffer(descriptor, true)
  }

  /// Adds a tag to `texture` in the graph's report; the graph itself ignores tags.
  pub fn tag_texture(&mut self, texture: GraphTexture, tag: &'static str) {
    self.textures[texture.get_index()].tags.push(tag);
  }

  /// Starts an encode group: later passes are recorded into their own encoder.
  pub fn begin_group(&mut self, name: &'static str) {
    self.groups.push(name);
  }

  /// Sets the owner of the passes declared after it, such as one view of a frame drawing several.
  ///
  /// [`GraphTimer::take`](crate::GraphTimer::take) reports each owner's passes separately.
  pub fn begin_owner(&mut self, owner: GraphOwner) {
    self.owner = owner;
  }

  /// Declares a raster pass; `name` appears in timings and reports.
  pub fn add_raster_pass(&mut self, name: &'static str) -> RasterPassBuilder<'_, 'a> {
    RasterPassBuilder::new(self, name)
  }

  /// Declares a compute pass; `name` appears in timings and reports.
  pub fn add_compute_pass(&mut self, name: &'static str) -> ComputePassBuilder<'_, 'a> {
    ComputePassBuilder::new(self, name)
  }

  /// Declares a pass that records on the command encoder itself, such as copies, clears or a hand-over; `name` appears
  /// in timings and reports.
  pub fn add_encoder_pass(&mut self, name: &'static str) -> EncoderPassBuilder<'_, 'a> {
    EncoderPassBuilder::new(self, name)
  }

  /// Compiles the graph: culls passes, pools transients, merges render passes and splits encode groups.
  ///
  /// # Errors
  ///
  /// Returns an error when a pass reads a transient before anything writes it, or a raster pass has no attachment,
  /// attachments of different sizes at their mips, an attachment that is repeated, missing or does not name its mip or
  /// layer, or another access to its own attachment besides sampling a read-only depth.
  pub fn compile(self, options: &GraphCompileOptions) -> XrfResult<CompiledGraph<'a>> {
    GraphCompiler::compile(self, options)
  }

  pub(crate) fn push_pass(&mut self, pass: GraphPass<'a>) {
    for (texture, access) in &pass.textures {
      self.textures[texture.get_index()].usage |= access.get_usage();
    }

    for target in pass.work.list_targets() {
      self.textures[target.texture.get_index()].usage |= wgpu::TextureUsages::RENDER_ATTACHMENT;
    }

    for (buffer, access) in &pass.buffers {
      self.buffers[buffer.get_index()].usage |= access.get_usage();
    }

    self.passes.push(pass);
  }

  fn push_texture(&mut self, descriptor: GraphTextureDescriptor, is_imported: bool) -> GraphTexture {
    self.textures.push(GraphTextureRecord {
      descriptor,
      is_imported,
      usage: wgpu::TextureUsages::empty(),
      owner: self.owner,
      tags: Vec::new(),
    });

    GraphTexture::new(self.textures.len() - 1)
  }

  fn push_buffer(&mut self, descriptor: GraphBufferDescriptor, is_imported: bool) -> GraphBuffer {
    self.buffers.push(GraphBufferRecord {
      descriptor,
      is_imported,
      usage: wgpu::BufferUsages::empty(),
    });

    GraphBuffer::new(self.buffers.len() - 1)
  }
}
