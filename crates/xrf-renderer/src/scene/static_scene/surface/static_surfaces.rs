use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_material::XraySurfaceDescriptor;
use xrf_renderer_contract::RenderAssetSource;
use xrf_renderer_core::FrameEncoder;
use xrf_visual::SectorSurface;

use crate::scene::static_scene::geometry::growable_buffer::GrowableBuffer;
use crate::scene::static_scene::item::sector::static_sector_surface::StaticSectorSurface;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::surface::build::static_surface_builder::StaticSurfaceBuilder;
use crate::scene::static_scene::surface::build::static_surface_request::StaticSurfaceRequest;
use crate::scene::static_scene::surface::build::static_surface_textures::StaticSurfaceTextures;
use crate::scene::static_scene::surface::static_model_surface::StaticModelSurface;
use crate::scene::static_scene::surface::static_model_surface_key::StaticModelSurfaceKey;
use crate::scene::static_scene::surface::static_surface::StaticSurface;
use crate::scene::static_scene::surface::static_surface_row::StaticSurfaceRow;
use crate::scene::static_scene::surface::static_surface_slots::StaticSurfaceSlots;
use crate::scene::static_scene::surface::static_surface_use::StaticSurfaceUse;
use crate::scene::texture::streaming::texture_streaming_surface::TextureStreamingSurface;
use crate::scene::texture::texture_cache::TextureCache;

/// Surfaces shared by every item of a static scene, one row each in one buffer, with the texture and environment slots
/// they sample.
///
/// The level's surfaces stay as long as the scene; a model's are dropped with the last model that uses them.
pub(crate) struct StaticSurfaces {
  pub buffer: GrowableBuffer,
  /// Slots of the level's surfaces, impostors included.
  level_slots: StaticSurfaceSlots,
  /// Use of each requested surface of the level, by its shader table entry; `None` for one that is never drawn.
  level_uses: HashMap<u16, Option<StaticSurfaceUse>>,
  /// Row of each impostor surface, by its shader table entry.
  impostor_rows: HashMap<u16, u32>,
  model_surfaces: HashMap<StaticModelSurfaceKey, StaticModelSurface>,
  /// Textures of the level's surfaces by row, shared with the streamer's loader thread; a model's row has none.
  streaming_surfaces: Arc<Vec<TextureStreamingSurface>>,
  /// Rows of dropped surfaces, taken before new ones.
  free_rows: Vec<u32>,
  /// Rows not yet written to the buffer, in the order they were taken.
  unwritten: Vec<StaticSurfaceRow>,
  /// Rows made so far, free ones included.
  count: u32,
}

impl StaticSurfaces {
  pub(crate) fn new(device: &wgpu::Device) -> Self {
    Self {
      // No surface uses row zero, so a slot left at zero still reads a valid row.
      buffer: GrowableBuffer::new(
        device,
        "static surfaces",
        wgpu::BufferUsages::STORAGE,
        bytemuck::bytes_of(&StaticSurface::default()),
      ),
      level_slots: StaticSurfaceSlots::default(),
      level_uses: HashMap::new(),
      impostor_rows: HashMap::new(),
      model_surfaces: HashMap::new(),
      streaming_surfaces: Arc::default(),
      free_rows: Vec::new(),
      unwritten: Vec::new(),
      count: 1,
    }
  }

  /// Writes the surfaces resolved since the last call to the shared buffer.
  pub(crate) fn put(&mut self, device: &wgpu::Device, encoder: &mut FrameEncoder) {
    for run in self.unwritten.chunk_by(|first, second| first.row + 1 == second.row) {
      let surfaces: Vec<StaticSurface> = run.iter().map(|it| it.surface).collect();
      let offset: u64 = u64::from(run[0].row) * size_of::<StaticSurface>() as u64;

      self
        .buffer
        .write(device, encoder, offset, bytemuck::cast_slice(&surfaces));
    }

    self.unwritten.clear();
  }

  /// Returns every texture slot the surfaces sample, repeats included.
  pub(crate) fn list_texture_slots(&self) -> impl Iterator<Item = u32> + '_ {
    self.list_slots().flat_map(|slots| slots.textures.iter().copied())
  }

  /// Returns every texture slot a model's `surfaces` sample, repeats included.
  pub(crate) fn list_model_texture_slots<'a>(
    &'a self,
    surfaces: &'a [StaticModelSurfaceKey],
  ) -> impl Iterator<Item = u32> + 'a {
    surfaces
      .iter()
      .filter_map(|key| self.model_surfaces.get(key))
      .flat_map(|held| held.slots.textures.iter().copied())
  }

  /// Returns every environment slot the environment-mapped surfaces sample, repeats included.
  pub(crate) fn list_environment_slots(&self) -> impl Iterator<Item = u32> + '_ {
    self.list_slots().flat_map(|slots| slots.environments.iter().copied())
  }

  /// Returns whether any distorting surface's map, in sight or not, has blue or is not loaded
  /// (`TextureCache::is_blue_free`).
  pub(crate) fn is_distortion_blurring(&self, textures: &TextureCache) -> bool {
    self
      .list_slots()
      .flat_map(|slots| &slots.distortions)
      .any(|slot| !textures.is_blue_free(*slot))
  }

  /// Returns how a surface of the level is drawn, adding its row on the first request; `None` for a surface that is
  /// never drawn.
  pub(crate) fn resolve_level(
    &mut self,
    request: StaticSurfaceRequest<'_>,
    textures: &mut TextureCache,
    source: &Arc<dyn RenderAssetSource>,
  ) -> Option<StaticSurfaceUse> {
    let entry: u16 = request.surface.shader_id;

    if let Some(known) = self.level_uses.get(&entry) {
      return *known;
    }

    let built = StaticSurfaceBuilder::build(
      request.surface,
      request.descriptor,
      &mut StaticSurfaceTextures {
        cache: textures,
        source,
        sampled: &mut self.level_slots.textures,
        is_streamed: true,
      },
    );
    let usage: Option<StaticSurfaceUse> = built.map(|(surface, class, material_type)| {
      self.level_slots.note(&surface);

      let row: u32 = self.push(surface);

      self.put_streaming_surface(row, &surface);

      StaticSurfaceUse::new(row, class, material_type, surface.flags)
    });

    self.level_uses.insert(entry, usage);

    usage
  }

  /// Returns how a surface of a model part is drawn, adding its row on the first request; `None` for a surface that is
  /// never drawn.
  ///
  /// The part holds the surface until `release_model`.
  pub(crate) fn resolve_model(
    &mut self,
    request: StaticSurfaceRequest<'_>,
    textures: &mut TextureCache,
    source: &Arc<dyn RenderAssetSource>,
  ) -> Option<StaticSurfaceUse> {
    let key: StaticModelSurfaceKey = StaticModelSurfaceKey::of(request.surface);

    if let Some(known) = self.model_surfaces.get_mut(&key) {
      known.parts += 1;

      return known.usage;
    }

    let mut slots: StaticSurfaceSlots = StaticSurfaceSlots::default();
    let built = StaticSurfaceBuilder::build(
      request.surface,
      request.descriptor,
      &mut StaticSurfaceTextures {
        cache: textures,
        source,
        sampled: &mut slots.textures,
        is_streamed: false,
      },
    );
    let usage: Option<StaticSurfaceUse> = built.map(|(mut surface, class, material_type)| {
      surface.flags |= StaticSurface::IS_MODEL;
      slots.note(&surface);

      StaticSurfaceUse::new(self.push(surface), class, material_type, surface.flags)
    });

    self
      .model_surfaces
      .insert(key, StaticModelSurface { usage, slots, parts: 1 });

    usage
  }

  /// Lets go of the surfaces of a removed model's parts, and drops each that no other part uses with its row and slots.
  pub(crate) fn release_model(&mut self, surfaces: &[StaticModelSurfaceKey]) {
    for key in surfaces {
      let Some(held) = self.model_surfaces.get_mut(key) else {
        continue;
      };

      held.parts -= 1;

      if held.parts == 0 {
        self.free_rows.extend(held.usage.map(|usage| usage.surface));
        self.model_surfaces.remove(key);
      }
    }
  }

  /// Returns the row of each of a sector's `surfaces` by its number in the sector, adding the new ones; zero for the
  /// number zero, which is no surface.
  pub(crate) fn resolve_sector(
    &mut self,
    surfaces: &[StaticSectorSurface],
    descriptors: &[XraySurfaceDescriptor],
    context: &mut StaticItemContext<'_>,
  ) -> Vec<u32> {
    let mut rows: Vec<u32> = vec![0];

    rows.extend(surfaces.iter().map(|StaticSectorSurface { surface, is_impostor }| {
      if *is_impostor {
        return self.resolve_impostor(surface, context.textures, context.source);
      }

      let request: StaticSurfaceRequest<'_> = StaticSurfaceRequest {
        surface,
        descriptor: descriptors.get(surface.shader_id as usize),
      };

      self
        .resolve_level(request, context.textures, context.source)
        .map_or(0, |it| it.surface)
    }));

    rows
  }

  /// Returns the row of an impostor surface, adding it the first time its shader table entry is requested.
  fn resolve_impostor(
    &mut self,
    surface: &SectorSurface,
    textures: &mut TextureCache,
    source: &Arc<dyn RenderAssetSource>,
  ) -> u32 {
    if let Some(row) = self.impostor_rows.get(&surface.shader_id) {
      return *row;
    }

    let built: StaticSurface = StaticSurfaceBuilder::build_impostor(
      surface,
      &mut StaticSurfaceTextures {
        cache: textures,
        source,
        sampled: &mut self.level_slots.textures,
        is_streamed: false,
      },
    );
    let row: u32 = self.push(built);

    self.impostor_rows.insert(surface.shader_id, row);

    row
  }

  /// Returns the textures of the level's surfaces by row.
  pub(crate) fn get_streaming_surfaces(&self) -> &Arc<Vec<TextureStreamingSurface>> {
    &self.streaming_surfaces
  }

  /// Stores the textures of a level `surface` for the streamer, whose measurement may still read the last ones.
  fn put_streaming_surface(&mut self, row: u32, surface: &StaticSurface) {
    let surfaces: &mut Vec<TextureStreamingSurface> = Arc::make_mut(&mut self.streaming_surfaces);

    if surfaces.len() <= row as usize {
      surfaces.resize(row as usize + 1, TextureStreamingSurface::default());
    }

    surfaces[row as usize] = TextureStreamingSurface::of(surface);
  }

  /// Returns the slots of the level's surfaces, then of each model surface.
  fn list_slots(&self) -> impl Iterator<Item = &StaticSurfaceSlots> {
    std::iter::once(&self.level_slots).chain(self.model_surfaces.values().map(|held| &held.slots))
  }

  /// Takes a row for `surface`, written with the next `put`, and returns it.
  fn push(&mut self, surface: StaticSurface) -> u32 {
    let row: u32 = self.free_rows.pop().unwrap_or_else(|| {
      self.count += 1;

      self.count - 1
    });

    self.unwritten.push(StaticSurfaceRow { row, surface });

    row
  }
}
