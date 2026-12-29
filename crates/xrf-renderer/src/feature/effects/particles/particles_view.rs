use std::ops::Range;

use xrf_renderer_core::{
  FrameEncoder, GraphColorAttachment, GraphDeclaration, GraphDepthAttachment, StorageArray, StorageValue,
};

use crate::feature::effects::over_scene::add_over_scene;
use crate::feature::effects::particles::particle_batch::ParticleBatch;
use crate::feature::effects::particles::particle_parameters::ParticleParameters;
use crate::feature::effects::particles::particle_pass::ParticlePass;
use crate::feature::effects::particles::particle_vertex::ParticleVertex;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::targets::screen_tiles::ScreenTiles;
use crate::scene::texture::texture_cache::TextureCache;

mod particles_view_fill;

/// Initial capacity of the vertex buffer in quads, doubled when exceeded.
const INITIAL_QUADS: u64 = 4096;

/// Particles of a level as one view draws them: its camera's effect quads, far to near, filled each frame by `fill`.
#[derive(Default)]
pub(crate) struct ParticlesView {
  vertices: Vec<ParticleVertex>,
  /// Blending effects' quads, far to near, a batch a run of one blend.
  batches: Vec<ParticleBatch>,
  /// Screen tiles those quads may touch.
  blended_tiles: ScreenTiles,
  /// Quads of the distorting effects that reach the screen, far to near.
  distortion_runs: Vec<Range<u32>>,
  /// Screen tiles those quads touch.
  distortion_tiles: ScreenTiles,
  /// Distinct texture slots those effects draw into the distortion target.
  distortion_slots: Vec<u32>,
  /// Number of effects drawn this frame.
  drawn: u32,
  /// Buffer of the quads, `None` until there are quads to draw and once released.
  vertex_buffer: Option<wgpu::Buffer>,
}

impl ParticlesView {
  /// Bytes of one quad in the vertex buffer.
  const QUAD_BYTES: u64 = ParticleVertex::CORNERS as u64 * size_of::<ParticleVertex>() as u64;

  /// Returns the number of effects drawn this frame.
  pub(crate) fn get_drawn(&self) -> u32 {
    self.drawn
  }

  /// Writes this frame's quads, growing the buffer up to the binding limit. The nearest quads past it are not drawn.
  pub(crate) fn upload(&mut self, device: &wgpu::Device, encoder: &mut FrameEncoder) {
    let most_quads: u64 = device.limits().max_storage_buffer_binding_size / Self::QUAD_BYTES;

    self.keep_quads(u32::try_from(most_quads).unwrap_or(u32::MAX));

    if self.vertices.is_empty() {
      return;
    }

    let size: u64 = (self.vertices.len() * size_of::<ParticleVertex>()) as u64;

    if self.vertex_buffer.as_ref().is_none_or(|buffer| size > buffer.size()) {
      let capacity: u64 = size
        .next_power_of_two()
        .max(INITIAL_QUADS * Self::QUAD_BYTES)
        .min(most_quads * Self::QUAD_BYTES);

      self.vertex_buffer = Some(Self::create_storage(device, capacity));
    }

    if let Some(buffer) = &self.vertex_buffer {
      encoder.write_buffer(buffer, 0, bytemuck::cast_slice(&self.vertices));
    }
  }

  /// Keeps the first `most` quads, far to near, and cuts the batches and the distortion runs to them.
  fn keep_quads(&mut self, most: u32) {
    if self.vertices.len() <= most as usize * ParticleVertex::CORNERS as usize {
      return;
    }

    self.vertices.truncate(most as usize * ParticleVertex::CORNERS as usize);
    self.batches.retain_mut(|batch| {
      batch.count = batch.count.min(most.saturating_sub(batch.first));

      batch.count > 0
    });
    self.distortion_runs.retain_mut(|run| {
      run.end = run.end.min(most);

      run.start < run.end
    });
  }

  /// Draws this frame's quads into the scene of the record, a layer of display values or a scene that holds them
  /// (`DisplayBlendFeature`), then the distorting ones into the distortion target, with the surfaces' records in
  /// `surfaces`.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    ViewRecord {
      passes,
      view,
      textures: texture_group,
      handles: targets,
      lit,
      ..
    }: ViewRecord<'a>,
    surfaces: &'a wgpu::Buffer,
  ) {
    let Some(vertex_buffer) = &self.vertex_buffer else {
      return;
    };
    let pass: &'a ParticlePass = &passes.effects.particles;
    let parameters: ParticleParameters<'_> = ParticleParameters {
      vertices: StorageArray::new(bindings.import_buffer(&mut *graph, "particle vertices", vertex_buffer)),
      surfaces: StorageArray::new(bindings.import_buffer(&mut *graph, "particle surfaces", surfaces)),
      lighting: lit.lighting,
      exposure: StorageValue::new(lit.exposure),
      sun_maps: lit.sun_maps,
      shadows: lit.shadows,
      depth_target: targets.depth,
      clamped_sampler: pass.get_clamped_sampler(),
    };

    if !self.batches.is_empty() {
      add_over_scene(&mut *graph, targets, "particles")
        .parameters(&parameters)
        .record(move |context| pass.record_colour(context, view, &parameters, texture_group, &self.batches));
    }

    if self.is_distorting() {
      graph
        .add_raster_pass("particle distortion")
        .parameters(&parameters)
        .color(GraphColorAttachment::new(targets.distortion, wgpu::LoadOp::Load))
        .depth(GraphDepthAttachment::new_read_only(targets.depth))
        .record(move |context| {
          pass.record_distortion(context, view, &parameters, texture_group, &self.distortion_runs);
        });
    }
  }

  /// Returns whether `add_passes` has particles to draw this frame.
  pub(crate) fn is_drawing(&self) -> bool {
    !self.batches.is_empty() || self.is_distorting()
  }

  /// Returns whether this frame's particles draw into the distortion target.
  pub(crate) fn is_distorting(&self) -> bool {
    !self.distortion_runs.is_empty()
  }

  /// Returns the screen tiles this frame's blending particles may touch.
  pub(crate) fn get_blended_tiles(&self) -> &ScreenTiles {
    &self.blended_tiles
  }

  /// Returns the screen tiles this frame's distorting particles touch.
  pub(crate) fn get_distortion_tiles(&self) -> &ScreenTiles {
    &self.distortion_tiles
  }

  /// Returns whether this frame's particles may blur the frame: a distorting one's map has some blue or is not loaded
  /// yet (`TextureCache::is_blue_free`).
  pub(crate) fn is_blurring(&self, textures: &TextureCache) -> bool {
    self.distortion_slots.iter().any(|slot| !textures.is_blue_free(*slot))
  }

  fn create_storage(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("particle vertices"),
      size,
      usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    })
  }
}

impl ViewFeature for ParticlesView {}
