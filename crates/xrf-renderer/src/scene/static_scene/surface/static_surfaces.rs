use std::sync::Arc;

use xrf_collections::{BTreeSet, HashMap};
use xrf_renderer_contract::RenderAssetSource;
use xrf_visual::SectorSurface;

use crate::scene::static_scene::geometry::growable_buffer::GrowableBuffer;
use crate::scene::static_scene::item::static_scene_writer::StaticSceneWriter;
use crate::scene::static_scene::surface::build::static_surface_ask::StaticSurfaceAsk;
use crate::scene::static_scene::surface::build::static_surface_builder::StaticSurfaceBuilder;
use crate::scene::static_scene::surface::static_surface::StaticSurface;
use crate::scene::static_scene::surface::static_surface_key::StaticSurfaceKey;
use crate::scene::static_scene::surface::static_surface_pass::StaticSurfacePass;
use crate::scene::static_scene::surface::static_surface_use::StaticSurfaceUse;
use crate::scene::texture::texture_cache::TextureCache;

/// Surfaces shared by every item of a static scene, one row each in one buffer, with the texture and environment slots
/// they sample.
pub(crate) struct StaticSurfaces {
  pub buffer: GrowableBuffer,
  /// Every texture slot the surfaces sample, in ascending order.
  pub texture_slots: BTreeSet<u32>,
  /// Every environment slot the environment-mapped surfaces sample.
  pub environment_slots: BTreeSet<u32>,
  /// Texture slots of the surfaces that draw into the distortion target.
  pub distortion_slots: BTreeSet<u32>,
  /// Row, class and material type of each requested surface; `None` for one that is never drawn.
  rows: HashMap<StaticSurfaceKey, Option<StaticSurfaceUse>>,
  /// Row of each impostor surface, by its shader table entry.
  impostor_rows: HashMap<u16, u32>,
  /// Rows made so far, both in the buffer and still held by a writer.
  count: u32,
}

impl StaticSurfaces {
  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
    let mut surfaces: Self = Self {
      buffer: GrowableBuffer::new(device, "static surfaces", wgpu::BufferUsages::STORAGE),
      texture_slots: BTreeSet::new(),
      environment_slots: BTreeSet::new(),
      distortion_slots: BTreeSet::new(),
      rows: HashMap::new(),
      impostor_rows: HashMap::new(),
      count: 1,
    };
    let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());

    // No surface uses row zero, so a slot left at zero still reads a valid row.
    surfaces.buffer.append(
      device,
      queue,
      &mut encoder,
      bytemuck::bytes_of(&StaticSurface::default()),
    );
    queue.submit([encoder.finish()]);

    surfaces
  }

  /// Appends the new surfaces of a writer to the shared buffer.
  pub(crate) fn put(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    encoder: &mut wgpu::CommandEncoder,
    writer: &StaticSceneWriter<'_>,
  ) {
    self
      .buffer
      .append(device, queue, encoder, bytemuck::cast_slice(&writer.surfaces));
  }

  /// Returns the row, class, material type and surface passes of `ask`'s surface, adding its row to `writer` on the
  /// first request; `None` for a surface that is never drawn.
  pub(crate) fn resolve(
    &mut self,
    writer: &mut StaticSceneWriter<'_>,
    StaticSurfaceAsk {
      key,
      surface,
      descriptor,
    }: StaticSurfaceAsk<'_>,
    textures: &mut TextureCache,
    source: &Arc<dyn RenderAssetSource>,
  ) -> Option<StaticSurfaceUse> {
    if let Some(known) = self.rows.get(&key) {
      return *known;
    }

    let is_model: bool = matches!(key, StaticSurfaceKey::Model { .. });
    let built = StaticSurfaceBuilder::build(surface, descriptor, textures, source, &mut self.texture_slots);
    let resolved: Option<StaticSurfaceUse> = built.map(|(mut row, class, material_type)| {
      if is_model {
        row.flags |= StaticSurface::IS_MODEL;
      }

      let passes: u32 = StaticSurfacePass::mask_of(row.flags);
      let is_still: bool = row.flags & StaticSurface::IS_STILL != 0;

      StaticSurfaceUse {
        surface: self.push(writer, row),
        class,
        material_type,
        is_still,
        passes,
      }
    });

    self.rows.insert(key, resolved);

    resolved
  }

  /// Returns the row of an impostor surface, adding it to `writer` the first time its shader table entry is requested.
  pub(crate) fn resolve_impostor(
    &mut self,
    writer: &mut StaticSceneWriter<'_>,
    surface: &SectorSurface,
    textures: &mut TextureCache,
    source: &Arc<dyn RenderAssetSource>,
  ) -> u32 {
    if let Some(row) = self.impostor_rows.get(&surface.shader_id) {
      return *row;
    }

    let built: StaticSurface = StaticSurfaceBuilder::build_impostor(surface, textures, source, &mut self.texture_slots);
    let row: u32 = self.push(writer, built);

    self.impostor_rows.insert(surface.shader_id, row);

    row
  }

  /// Returns whether any distorting surface's map, in sight or not, has blue or is not loaded
  /// (`TextureCache::is_blue_free`).
  pub(crate) fn is_distortion_blurring(&self, textures: &TextureCache) -> bool {
    self.distortion_slots.iter().any(|slot| !textures.is_blue_free(*slot))
  }

  /// Appends a row to `writer`, records its environment and distortion slots, and returns its index.
  fn push(&mut self, writer: &mut StaticSceneWriter<'_>, surface: StaticSurface) -> u32 {
    let environment: u32 = surface.textures[StaticSurface::ENVIRONMENT];

    if environment != 0 {
      self.environment_slots.insert(environment);
    }

    if surface.flags & StaticSurface::IS_DISTORTING != 0 {
      self.distortion_slots.insert(surface.distortion);
    }

    writer.surfaces.push(surface);
    self.count += 1;

    self.count - 1
  }
}
