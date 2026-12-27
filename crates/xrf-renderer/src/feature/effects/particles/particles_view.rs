use std::ops::Range;

use xrf_math::glam::{Mat4, Vec3};
use xrf_particles::ParticleEffectInstance;
use xrf_renderer_core::{GraphColorAttachment, GraphDeclaration, GraphDepthAttachment, StorageArray, StorageValue};

use crate::feature::effects::over_scene::add_over_scene;
use crate::feature::effects::particles::particle_batch::ParticleBatch;
use crate::feature::effects::particles::particle_parameters::ParticleParameters;
use crate::feature::effects::particles::particle_pass::ParticlePass;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::targets::screen_tiles::ScreenTiles;
use crate::scene::level::particles::particle_blend::ParticleBlend;
use crate::scene::level::particles::particle_sprite::ParticleSprite;
use crate::scene::level::particles::particle_surface::ParticleSurface;
use crate::scene::level::particles::particle_vertex::ParticleVertex;
use crate::scene::texture::texture_cache::TextureCache;

/// Initial capacity of the vertex buffer in quads, doubled when exceeded.
const INITIAL_QUADS: u64 = 4096;

/// Particles of a level as one view draws them: its camera's effect quads, far to near, filled each frame by
/// `LevelParticles::fill`.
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

  /// Forgets last frame's quads.
  pub(crate) fn clear(&mut self) {
    self.vertices.clear();
    self.batches.clear();
    self.blended_tiles = ScreenTiles::default();
    self.distortion_runs.clear();
    self.distortion_tiles = ScreenTiles::default();
    self.distortion_slots.clear();
    self.drawn = 0;
  }

  /// Appends an effect's quads as `sprite` faces them: to a batch of its blend where `drawing` blends, and to a
  /// distortion run where it distorts and a quad reaches the screen.
  pub(crate) fn push_effect(
    &mut self,
    sprite: &ParticleSprite,
    effect: &ParticleEffectInstance,
    surface: u32,
    drawing: &ParticleSurface,
  ) {
    let (blend, is_distorting): (Option<ParticleBlend>, bool) = (drawing.blend, drawing.is_distorting);
    let first: u32 = self.vertices.len() as u32 / ParticleVertex::CORNERS;

    sprite.push(effect, surface, &mut self.vertices);

    let end: u32 = self.vertices.len() as u32 / ParticleVertex::CORNERS;

    if let Some(blend) = blend {
      self.cover_blended(sprite.get_view_projection(), first..end);

      match self.batches.last_mut() {
        Some(last) if last.blend == blend && last.first + last.count == first => last.count = end - last.first,
        _ => self.batches.push(ParticleBatch {
          blend,
          first,
          count: end - first,
        }),
      }
    }

    if is_distorting && self.cover_distortion(sprite.get_view_projection(), first..end) {
      match self.distortion_runs.last_mut() {
        Some(last) if last.end == first => last.end = end,
        _ => self.distortion_runs.push(first..end),
      }

      if !self.distortion_slots.contains(&drawing.record.distortion) {
        self.distortion_slots.push(drawing.record.distortion);
      }
    }

    self.drawn += 1;
  }

  /// Marks the tiles the box around `quads` may touch on the screen of `view_projection`.
  fn cover_blended(&mut self, view_projection: Mat4, quads: Range<u32>) {
    let corners: Range<usize> =
      (quads.start * ParticleVertex::CORNERS) as usize..(quads.end * ParticleVertex::CORNERS) as usize;
    let (low, high): (Vec3, Vec3) = self.vertices[corners]
      .iter()
      .fold((Vec3::MAX, Vec3::MIN), |(low, high), corner| {
        (low.min(corner.position), high.max(corner.position))
      });

    if low.cmple(high).all() {
      self.blended_tiles.cover_box(view_projection, low, high);
    }
  }

  /// Marks the tiles `quads` touch on the screen of `view_projection`, and returns whether any does.
  fn cover_distortion(&mut self, view_projection: Mat4, quads: Range<u32>) -> bool {
    let corners: usize = ParticleVertex::CORNERS as usize;
    let mut tiles: ScreenTiles = ScreenTiles::default();

    for quad in self.vertices[quads.start as usize * corners..quads.end as usize * corners].chunks_exact(corners) {
      let points: [Vec3; 4] = std::array::from_fn(|corner| quad[corner].position);

      tiles.cover_hull(view_projection, &points);
    }

    self.distortion_tiles.cover_tiles(&tiles);

    !tiles.is_empty()
  }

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
