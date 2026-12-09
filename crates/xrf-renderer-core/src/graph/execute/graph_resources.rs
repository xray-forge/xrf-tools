use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};

use crate::graph::access::GraphTarget;
use crate::graph::compile::{CompiledGraph, TransientSlot};
use crate::graph::execute::graph_bindings::GraphBindings;
use crate::graph::execute::graph_resolved_texture::GraphResolvedTexture;
use crate::graph::pool::{AttachmentViewCache, TransientBufferKey, TransientPool, TransientTextureKey};
use crate::graph::record::{GraphBufferRecord, GraphTextureRecord};
use crate::graph::resource::{GraphBuffer, GraphTexture, GraphTextureDescriptor};

/// Every resource of a compiled graph resolved for the frame: transients from the pool, imports from their bindings,
/// the views of one mip and layer its render passes draw into, and the upload ring's buffer. A culled resource is
/// resolved to nothing.
pub(crate) struct GraphResources<'r> {
  textures: Vec<Option<GraphResolvedTexture<'r>>>,
  /// Each attachment of a texture with mips or layers.
  attachments: HashMap<GraphTarget, wgpu::TextureView>,
  buffers: Vec<Option<&'r wgpu::Buffer>>,
  pub(crate) upload: &'r wgpu::Buffer,
}

impl<'r> GraphResources<'r> {
  /// Resolves what `graph`'s surviving passes name: transients from `pool`, which holds a resource for each slot, and
  /// imports from `bindings`.
  ///
  /// # Errors
  ///
  /// Returns an error for an import not bound, or bound to a resource of another size, format or too little usage.
  pub(crate) fn resolve(
    graph: &CompiledGraph<'_>,
    pool: &'r TransientPool,
    bindings: &GraphBindings<'r>,
    upload: &'r wgpu::Buffer,
  ) -> XrfResult<Self> {
    let mut resolved: Self = Self {
      textures: vec![None; graph.textures.len()],
      attachments: HashMap::new(),
      buffers: vec![None; graph.buffers.len()],
      upload,
    };
    let mut used_textures: Vec<bool> = vec![false; graph.textures.len()];
    let mut used_buffers: Vec<bool> = vec![false; graph.buffers.len()];

    for pass in &graph.passes {
      for texture in &pass.textures {
        used_textures[texture.get_index()] = true;
      }

      for buffer in &pass.buffers {
        used_buffers[buffer.get_index()] = true;
      }
    }

    for (index, record) in graph.textures.iter().enumerate() {
      if !used_textures[index] {
        continue;
      }

      let texture: GraphTexture = GraphTexture::new(index);

      resolved.textures[index] = Some(if record.is_imported {
        Self::find_bound_texture(bindings, texture, record)?
      } else {
        let slot: &TransientSlot<TransientTextureKey> = graph
          .get_texture_slot(texture)
          .expect("every used transient texture has a slot");
        let pooled = pool.get_texture(&slot.key, slot.ordinal);

        GraphResolvedTexture {
          texture: &pooled.texture,
          view: &pooled.view,
        }
      });
    }

    for (index, record) in graph.buffers.iter().enumerate() {
      if !used_buffers[index] {
        continue;
      }

      let buffer: GraphBuffer = GraphBuffer::new(index);

      resolved.buffers[index] = Some(if record.is_imported {
        Self::find_bound_buffer(bindings, buffer, record)?
      } else {
        let slot: &TransientSlot<TransientBufferKey> = graph
          .get_buffer_slot(buffer)
          .expect("every used transient buffer has a slot");

        &pool.get_buffer(&slot.key, slot.ordinal).buffer
      });
    }

    Ok(resolved)
  }

  /// Takes from `views` a view of the one mip and layer each of `graph`'s render passes draws into, where a texture has
  /// more than the one its whole view shows.
  pub(crate) fn view_attachments(&mut self, graph: &CompiledGraph<'_>, views: &mut AttachmentViewCache) {
    for target in graph.passes.iter().flat_map(|pass| pass.pass.work.list_targets()) {
      let index: usize = target.texture.get_index();
      let descriptor: &GraphTextureDescriptor = &graph.textures[index].descriptor;
      let is_whole: bool =
        descriptor.mip_level_count == 1 && descriptor.view_dimension == wgpu::TextureViewDimension::D2;

      if let Some(resolved) = self.textures[index].filter(|_| !is_whole) {
        self
          .attachments
          .entry(target)
          .or_insert_with(|| views.get_view(resolved.texture, target, descriptor.label));
      }
    }
  }

  /// The texture behind a handle.
  ///
  /// # Panics
  ///
  /// When the handle names a texture no surviving pass declares. A pass's scope refuses an undeclared handle in debug
  /// builds; a release build reaches this only for one no pass declares at all.
  pub(crate) fn get_texture(&self, texture: GraphTexture) -> GraphResolvedTexture<'r> {
    self.textures[texture.get_index()].unwrap_or_else(|| panic!("Graph texture {} is not resolved", texture.index))
  }

  /// The view a render pass draws into `target` through: the texture's whole view where it has one mip and layer.
  pub(crate) fn get_attachment(&self, target: GraphTarget) -> &wgpu::TextureView {
    self
      .attachments
      .get(&target)
      .unwrap_or_else(|| self.get_texture(target.texture).view)
  }

  /// The buffer behind a handle.
  ///
  /// # Panics
  ///
  /// When the handle names a buffer no surviving pass declares. A pass's scope refuses an undeclared handle in debug
  /// builds; a release build reaches this only for one no pass declares at all.
  pub(crate) fn get_buffer(&self, buffer: GraphBuffer) -> &'r wgpu::Buffer {
    self.buffers[buffer.get_index()].unwrap_or_else(|| panic!("Graph buffer {} is not resolved", buffer.index))
  }

  fn find_bound_texture(
    bindings: &GraphBindings<'r>,
    texture: GraphTexture,
    record: &GraphTextureRecord,
  ) -> XrfResult<GraphResolvedTexture<'r>> {
    let descriptor: &GraphTextureDescriptor = &record.descriptor;
    let bound: GraphResolvedTexture<'r> = *bindings
      .textures
      .get(&texture)
      .ok_or_else(|| XrfError::invalid(format!("Imported texture '{}' is not bound", descriptor.label)))?;
    let texture: &wgpu::Texture = bound.texture;

    if texture.size() != descriptor.size
      || texture.format() != descriptor.format
      || texture.mip_level_count() != descriptor.mip_level_count
      || !texture.usage().contains(record.usage)
    {
      return Err(XrfError::invalid(format!(
        "Imported texture '{}' is bound to a {:?} {:?} texture of {} mips with usage {:?}, where {:?} {:?} of {} mips \
         with {:?} is declared",
        descriptor.label,
        texture.size(),
        texture.format(),
        texture.mip_level_count(),
        texture.usage(),
        descriptor.size,
        descriptor.format,
        descriptor.mip_level_count,
        record.usage
      )));
    }

    Ok(bound)
  }

  fn find_bound_buffer(
    bindings: &GraphBindings<'r>,
    buffer: GraphBuffer,
    record: &GraphBufferRecord,
  ) -> XrfResult<&'r wgpu::Buffer> {
    let bound: &'r wgpu::Buffer = bindings
      .buffers
      .get(&buffer)
      .copied()
      .ok_or_else(|| XrfError::invalid(format!("Imported buffer '{}' is not bound", record.descriptor.label)))?;

    if !bound.usage().contains(record.usage) || bound.size() < record.descriptor.size {
      return Err(XrfError::invalid(format!(
        "Imported buffer '{}' is bound to one of {} bytes with usage {:?}, where {} bytes with {:?} are declared",
        record.descriptor.label,
        bound.size(),
        bound.usage(),
        record.descriptor.size,
        record.usage
      )));
    }

    Ok(bound)
  }
}
