use xrf_math::glam::{Vec2, Vec4};
use xrf_renderer_core::{FrameEncoder, GraphDeclaration, GraphTexture, UniformBinding};

use crate::feature::effects::rain::shadow::rain_shadow_textures::RainShadowTextures;
use crate::feature::lighting::shadows::shadow_frame::ShadowFrame;
use crate::feature::lighting::shadows::top_down::top_down_map::TopDownMap;
use crate::feature::lighting::shadows::top_down::top_down_shape::TopDownShape;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::view::level_passes::LevelPasses;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::feature::weather::water::water_uniform::WaterUniform;
use crate::feature::weather::wet::puddles::grass_puddles_uniform::GrassPuddlesUniform;
use crate::feature::weather::wet::puddles::level_surface_inputs::LevelSurfaceInputs;
use crate::feature::weather::wet::puddles::level_surface_textures::LevelSurfaceTextures;
use crate::feature::weather::wet::puddles::lowest_heights_parameters::LowestHeightsParameters;
use crate::feature::weather::wet::puddles::puddle_fires::PuddleFires;
use crate::feature::weather::wet::puddles::puddle_keep_inputs::PuddleKeepInputs;
use crate::feature::weather::wet::puddles::puddle_keep_parameters::PuddleKeepParameters;
use crate::feature::weather::wet::puddles::puddle_sites_parameters::PuddleSitesParameters;
use crate::feature::weather::wet::puddles::puddle_sites_uniform::PuddleSitesUniform;
use crate::feature::weather::wet::puddles::surface_window::SurfaceWindow;
use crate::feature::weather::wet::slanted_rain::slanted_rain_map::SlantedRainMap;
use crate::feature::weather::wet::slanted_rain::slanted_rain_parameters::SlantedRainParameters;
use crate::feature::weather::wet::wet_feature::WetFeature;
use crate::feature::weather::wet::wet_uniform::WetUniform;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;

/// Level's surface around the camera, on which the puddled rain places its puddles.
///
/// It holds a top-down map without trees and the water over the same square. Each time a map is drawn, the lowest
/// heights and one puddle site a cell are placed from them, where a puddle fits whole and clear of the level's fires.
/// Each frame then decides the puddle of each site, which the wetting draws.
///
/// It also holds how much slanted rain reaches it under the rain shadow map (`SlantedRainMap`).
pub(crate) struct LevelSurface {
  pub map: TopDownMap,
  pub water: TopDownMap,
  pub lowest: wgpu::TextureView,
  sites: wgpu::TextureView,
  pub puddles: wgpu::TextureView,
  fires: PuddleFires,
  slanted_rain: SlantedRainMap,
}

impl LevelSurface {
  pub(crate) const HEIGHT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;
  pub(crate) const SITES_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba32Float;
  /// Side of a site cell in metres. The cells are fixed to the world, so a site stays in place as the map moves, by
  /// steps that are no whole number of cells.
  pub(crate) const SITE_CELL: f32 = 6.0;

  pub(crate) fn new(device: &wgpu::Device, view_layout: &wgpu::BindGroupLayout) -> Self {
    let shape: TopDownShape = TopDownShape::LEVEL_SURFACE;
    let cells: u32 = Self::get_cells(shape);
    let create = |label: &str, size: u32, format: wgpu::TextureFormat| -> wgpu::TextureView {
      device
        .create_texture(&wgpu::TextureDescriptor {
          label: Some(label),
          size: wgpu::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
          },
          mip_level_count: 1,
          sample_count: 1,
          dimension: wgpu::TextureDimension::D2,
          format,
          usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
          view_formats: &[],
          texture_binding_view_dimension: None,
        })
        .create_view(&Default::default())
    };

    Self {
      map: TopDownMap::new(device, view_layout, shape),
      water: TopDownMap::new(device, view_layout, TopDownShape::LEVEL_WATER),
      lowest: create("level surface lowest", shape.resolution, Self::HEIGHT_FORMAT),
      sites: create("puddle sites", cells, Self::SITES_FORMAT),
      puddles: create("puddles", cells, Self::SITES_FORMAT),
      fires: PuddleFires::new(),
      slanted_rain: SlantedRainMap::new(device),
    }
  }

  /// Returns the site cells along a side of a map of `shape`.
  fn get_cells(shape: TopDownShape) -> u32 {
    (shape.width / Self::SITE_CELL) as u32
  }

  /// Centres the surface and its water over the camera, and offers `scheduler` a draw of each map that moved or whose
  /// scene changed.
  ///
  /// Both maps take the same frame, as the sites read the water through the surface's window. Changed `fires` place the
  /// sites again, since a level's lights may stream in after its surface was drawn.
  pub(crate) fn offer(&mut self, frame: &ShadowFrame<'_>, fires: &[Vec2], scheduler: &mut TimeSliceScheduler) {
    self.map.offer(frame, scheduler);
    self.water.offer(frame, scheduler);
    self.fires.offer(fires);
  }

  /// Prepares the draws that `scheduler` granted, with their regions as views of `culls`; `encoder` takes the uploads.
  pub(crate) fn commit(
    &mut self,
    encoder: &mut FrameEncoder,
    frame: &ShadowFrame<'_>,
    (scheduler, culls): (&TimeSliceScheduler, &mut ShadowCulls),
  ) {
    self.map.commit(encoder, frame, (scheduler, &mut *culls));
    self.water.commit(encoder, frame, (scheduler, culls));
  }

  pub(crate) fn get_window(&self) -> SurfaceWindow {
    SurfaceWindow {
      window: self.map.get_window(),
      shape: Self::pack_shape(self.map.get_shape()),
    }
  }

  /// Returns the last frame's puddles for planting the grass, or the `dry` fallback without a surface.
  ///
  /// The uniform marks puddles only when the `wet` surfaces draw them, out to their distance.
  pub(crate) fn get_grass_puddles<'a>(
    surface: Option<&'a Self>,
    dry: &'a wgpu::TextureView,
    wet: &WetFeature,
  ) -> (&'a wgpu::TextureView, GrassPuddlesUniform) {
    let SurfaceWindow { window, shape } = surface.map_or(Self::get_unmade_window(), Self::get_window);
    let uniform: GrassPuddlesUniform = GrassPuddlesUniform::new(window, shape);

    (
      surface.map_or(dry, |surface| &surface.puddles),
      wet
        .get_puddle_distance()
        .map_or(uniform, |distance| uniform.with_puddles(distance)),
    )
  }

  /// Returns the window of a surface that does not exist yet.
  pub(crate) fn get_unmade_window() -> SurfaceWindow {
    let shape: TopDownShape = TopDownShape::LEVEL_SURFACE;

    SurfaceWindow {
      window: TopDownMap::get_unmade_window(shape),
      shape: Self::pack_shape(shape),
    }
  }

  /// Returns the water window of a surface that does not exist yet.
  pub(crate) fn get_unmade_water_window() -> Vec4 {
    TopDownMap::get_unmade_window(TopDownShape::LEVEL_WATER)
  }

  /// Returns the side of a surface map in texels, its depth in metres and the side of a site cell in metres.
  fn pack_shape(shape: TopDownShape) -> Vec4 {
    Vec4::new(shape.resolution as f32, shape.depth, Self::SITE_CELL, 0.0)
  }

  /// Returns the window of the water map: its centre in `x` and `z`, its half width and the height it is seen from. Its
  /// shape is that of the surface.
  pub(crate) fn get_water_window(&self) -> Vec4 {
    self.water.get_window()
  }

  /// Adds the passes of a `surface` for the puddled wetting and returns its textures, or dry fallbacks without a
  /// surface or without the wet surfaces' settings.
  pub(crate) fn add_surface_passes<'a>(
    surface: Option<&'a Self>,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    LevelSurfaceInputs { cover, wet, water }: LevelSurfaceInputs<'_>,
  ) -> LevelSurfaceTextures {
    let passes: LevelPasses<'a> = record.passes;

    if let (Some(surface), Some(wet)) = (surface, wet) {
      let keep: PuddleKeepInputs<'_> = PuddleKeepInputs {
        wet,
        noise: &passes.weather.water.get_maps().perlin,
        sampler: passes.weather.wet.get_sampler(),
      };
      let water: UniformBinding<WaterUniform> = runtime.push_uniform(water);

      return surface.add_passes(
        GraphDeclaration::new(graph, bindings, runtime),
        record,
        cover,
        water,
        keep,
      );
    }

    LevelSurfaceTextures {
      lowest: record.handles.nothing,
      puddles: record.handles.nothing,
      slanted_rain: record.handles.nothing,
      water: bindings.import_view(&mut *graph, "level water none", &passes.fallback_textures.depth),
    }
  }

  /// Adds the due top-down maps, the placing of the sites after either map or the fires changed, this frame's puddles
  /// and the slanted rain under `cover`. Returns the textures that the wet passes read.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    cover: Option<RainShadowTextures>,
    water: UniformBinding<WaterUniform>,
    keep: PuddleKeepInputs<'a>,
  ) -> LevelSurfaceTextures {
    let passes: LevelPasses<'a> = record.passes;
    let lowest: GraphTexture = bindings.import_view(&mut *graph, "level surface lowest", &self.lowest);
    let sites: GraphTexture = bindings.import_view(&mut *graph, "puddle sites", &self.sites);
    let puddles: GraphTexture = bindings.import_view(&mut *graph, "puddles", &self.puddles);
    let water_depth: GraphTexture = bindings.import_view(&mut *graph, "level water", &self.water.depth);
    let cells: u32 = Self::get_cells(self.map.get_shape());

    self.water.add_passes(
      GraphDeclaration::new(graph, bindings, runtime),
      record,
      water_depth,
      Some(water),
    );

    // The maps are drawn on different frames, so either one places the sites again. Sites placed before newly streamed
    // water is drawn would stand under it.
    if self.map.is_due() || self.water.is_due() || self.fires.is_due() {
      self.add_placing_passes(GraphDeclaration::new(graph, bindings, runtime), record, water_depth);
    }

    let keeping: PuddleKeepParameters<'a> = PuddleKeepParameters {
      kept_sites: sites,
      region_noise: bindings.import_view(&mut *graph, "puddle region noise", keep.noise),
      noise_sampler: keep.sampler,
      wet: keep.wet,
      puddles,
    };

    graph
      .add_compute_pass("puddles")
      .parameters(&keeping)
      .record(move |context| passes.weather.puddle_sites.record_keep(context, cells, &keeping));

    LevelSurfaceTextures {
      lowest,
      puddles,
      slanted_rain: self.add_slanted_rain(
        GraphDeclaration::new(graph, bindings, runtime),
        record,
        cover,
        (lowest, keep.wet),
      ),
      water: water_depth,
    }
  }

  /// Finds the slanted rain on the `lowest` heights again where they or `cover` are drawn this frame, and returns its
  /// map, or the empty fallback without a cover or before the surface's first draw, when no ground is known.
  fn add_slanted_rain<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    cover: Option<RainShadowTextures>,
    (lowest, wet): (GraphTexture, UniformBinding<WetUniform>),
  ) -> GraphTexture {
    let Some(cover) = cover.filter(|_| self.map.is_drawn()) else {
      return record.handles.nothing;
    };
    let slanted_rain: GraphTexture = self
      .slanted_rain
      .import(GraphDeclaration::new(graph, bindings, runtime));

    if cover.is_due || self.map.is_due() {
      SlantedRainMap::add_pass(
        GraphDeclaration::new(graph, bindings, runtime),
        record,
        SlantedRainParameters {
          cover: cover.depth,
          cover_pyramid: cover.pyramid,
          surface_lowest: lowest,
          wet,
          slanted_rain,
        },
      );
    }

    slanted_rain
  }

  /// Draws the surface map where due, and places the lowest heights and the sites from it and the water.
  fn add_placing_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    water_depth: GraphTexture,
  ) {
    let passes: LevelPasses<'a> = record.passes;
    let surface: GraphTexture = bindings.import_view(&mut *graph, "level surface", &self.map.depth);
    let lowest: GraphTexture = bindings.import_view(&mut *graph, "level surface lowest", &self.lowest);
    let sites: GraphTexture = bindings.import_view(&mut *graph, "puddle sites", &self.sites);

    self
      .map
      .add_passes(GraphDeclaration::new(graph, bindings, runtime), record, surface, None);

    let SurfaceWindow { window, shape } = self.get_window();
    let uniform: UniformBinding<PuddleSitesUniform> = runtime.push_uniform(&PuddleSitesUniform {
      window,
      shape,
      water_window: self.get_water_window(),
      fires: self.fires.get_nearest(Vec2::new(window.x, window.y)),
    });
    let heights: LowestHeightsParameters = LowestHeightsParameters {
      surface,
      lowest,
      shape: uniform,
    };
    let placing: PuddleSitesParameters = PuddleSitesParameters {
      shape: uniform,
      heights: lowest,
      water: water_depth,
      sites,
    };
    let shape: TopDownShape = self.map.get_shape();
    let cells: u32 = Self::get_cells(shape);

    graph
      .add_compute_pass("puddle sites")
      .parameters(&heights)
      .parameters(&placing)
      .record(move |context| {
        passes
          .weather
          .puddle_sites
          .record(context, shape.resolution, cells, &heights, &placing);
      });
  }
}

impl ViewFeature for LevelSurface {
  /// Drops what the unsubmitted frame drew, so the maps are drawn and the sites placed again.
  fn abandon_frame(&mut self) {
    self.map.abandon_frame();
    self.water.abandon_frame();
    self.fires.abandon_frame();
  }

  /// Draws both maps again at once after a cut, around the new place of the camera.
  fn restart(&mut self, restart: ViewRestart) {
    if restart == ViewRestart::Cut {
      self.map.cut();
      self.water.cut();
    }
  }
}
