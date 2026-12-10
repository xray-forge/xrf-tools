use xrf_math::glam::{Vec2, Vec4};
use xrf_renderer_core::{GraphDeclaration, GraphTexture, UniformBinding};

use crate::feature::lighting::shadows::shadow_frame::ShadowFrame;
use crate::feature::lighting::shadows::top_down::top_down_map::TopDownMap;
use crate::feature::lighting::shadows::top_down::top_down_shape::TopDownShape;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::weather::water::water_uniform::WaterUniform;
use crate::feature::weather::wet::puddles::grass_puddles_uniform::GrassPuddlesUniform;
use crate::feature::weather::wet::puddles::lowest_heights_parameters::LowestHeightsParameters;
use crate::feature::weather::wet::puddles::puddle_keep_inputs::PuddleKeepInputs;
use crate::feature::weather::wet::puddles::puddle_keep_parameters::PuddleKeepParameters;
use crate::feature::weather::wet::puddles::puddle_sites_parameters::PuddleSitesParameters;
use crate::feature::weather::wet::puddles::puddle_sites_uniform::PuddleSitesUniform;
use crate::feature::weather::wet::puddles::surface_window::SurfaceWindow;
use crate::feature::weather::wet::wet_feature::WetFeature;
use crate::feature::weather::wet::wet_uniform::WetUniform;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::pass::level_passes::LevelPasses;

/// The level's surface around the camera, which the puddled rain places its puddles on: its top-down map without its
/// trees, its water over the same square, and what is placed from them each time they are drawn, kept until they are
/// drawn again: the surface's lowest heights, and a puddle site a cell where a puddle may stand whole, clear of the
/// level's fires; and each frame, the puddle each site holds, which the wetting draws.
pub(crate) struct LevelSurface {
  pub map: TopDownMap,
  pub water: TopDownMap,
  pub lowest: wgpu::TextureView,
  sites: wgpu::TextureView,
  pub puddles: wgpu::TextureView,
  /// The level's fires, by `x` and `z`, which the sites keep clear of.
  fires: Vec<Vec2>,
  /// Whether the fires changed this frame, which places the sites again.
  is_fire_due: bool,
}

impl LevelSurface {
  pub(crate) const HEIGHT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;
  pub(crate) const SITES_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba32Float;
  /// Metres a cell of sites is across; the cells are the world's, not the map's, so a site stays put as the map moves
  /// by its step, which is no whole number of them.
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
      fires: Vec::new(),
      is_fire_due: false,
    }
  }

  /// Cells of sites a side of a map of a shape.
  fn get_cells(shape: TopDownShape) -> u32 {
    (shape.width / Self::SITE_CELL) as u32
  }

  /// Centres it and its water over the camera, offering `scheduler` a draw of each where it moved or the scene changed
  /// under it; both alike, as the sites read the water through the surface's window. Takes the level's `fires`,
  /// placing the sites again where they changed: a level's lights may stream in after its surface was drawn.
  pub(crate) fn offer(&mut self, frame: &ShadowFrame<'_>, fires: &[Vec2], scheduler: &mut TimeSliceScheduler) {
    self.map.offer(frame, scheduler);
    self.water.offer(frame, scheduler);
    self.is_fire_due = self.fires != fires;

    if self.is_fire_due {
      self.fires = fires.to_vec();
    }
  }

  /// Readies the draws `scheduler` granted, their regions views of `culls`; `encoder` takes what readying them writes.
  pub(crate) fn commit(
    &mut self,
    encoder: &mut FrameEncoder,
    frame: &ShadowFrame<'_>,
    (scheduler, culls): (&TimeSliceScheduler, &mut ShadowCulls),
  ) {
    self.map.commit(encoder, frame, (scheduler, &mut *culls));
    self.water.commit(encoder, frame, (scheduler, culls));
  }

  /// Forgets what this frame drew, where its frame was not submitted: drawn again, and the sites placed again.
  pub(crate) fn abandon_frame(&mut self) {
    self.map.abandon_frame();
    self.water.abandon_frame();

    if self.is_fire_due {
      self.is_fire_due = false;
      self.fires.clear();
    }
  }

  pub(crate) fn get_window(&self) -> SurfaceWindow {
    SurfaceWindow {
      window: self.map.get_window(),
      shape: Self::pack_shape(self.map.get_shape()),
    }
  }

  /// Last frame's puddles for the grass to plant around: a surface's and its window, or the `dry` stand-in where none
  /// is made; marked as puddles only where the `wet` surfaces draw any, as far as they draw them.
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

  /// The window of a surface not made yet.
  pub(crate) fn get_unmade_window() -> SurfaceWindow {
    let shape: TopDownShape = TopDownShape::LEVEL_SURFACE;

    SurfaceWindow {
      window: TopDownMap::get_unmade_window(shape),
      shape: Self::pack_shape(shape),
    }
  }

  /// The water's window of a surface not made yet.
  pub(crate) fn get_unmade_water_window() -> Vec4 {
    TopDownMap::get_unmade_window(TopDownShape::LEVEL_WATER)
  }

  /// A surface map's texels across and the metres it reaches down, beside the metres a cell of sites is across.
  fn pack_shape(shape: TopDownShape) -> Vec4 {
    Vec4::new(shape.resolution as f32, shape.depth, Self::SITE_CELL, 0.0)
  }

  /// The water map's centre in `x` and `z`, its half width and the height it is seen from, its shape the surface's.
  pub(crate) fn get_water_window(&self) -> Vec4 {
    self.water.get_window()
  }

  /// Adds a surface's passes where the puddled wetting places its puddles by it (`surface`, with the wet surfaces'
  /// uniform), `water` lifting the water's waves: its draws, what is placed from them, then this frame's puddles.
  /// Answers its lowest heights, its puddles and its water as the graph knows them; the dry stand-ins otherwise.
  pub(crate) fn add_surface_passes<'a>(
    surface: Option<&'a Self>,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    wet: Option<UniformBinding<WetUniform>>,
    water: &WaterUniform,
  ) -> [GraphTexture; 3] {
    let passes: LevelPasses<'a> = record.passes;

    if let (Some(surface), Some(wet)) = (surface, wet) {
      let keep: PuddleKeepInputs<'_> = PuddleKeepInputs {
        wet,
        noise: &passes.weather.water.get_maps().perlin,
        sampler: passes.weather.wet.get_sampler(),
      };
      let water: UniformBinding<WaterUniform> = runtime.push_uniform(water);

      return surface.add_passes(GraphDeclaration::new(graph, bindings, runtime), record, water, keep);
    }

    let [lowest, puddles, water]: [&'a wgpu::TextureView; 3] = passes.weather.wet.get_dry();

    [
      bindings.import_view(&mut *graph, "level surface lowest", lowest),
      bindings.import_view(&mut *graph, "puddles", puddles),
      bindings.import_view(&mut *graph, "level water", water),
    ]
  }

  /// Declares the level surface's passes: the top-down maps where due, the puddle sites placed again where either map
  /// or the fires changed, and this frame's puddles kept. Answers the lowest heights, the puddles and the level water's
  /// depth, which the wet passes read.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    water: UniformBinding<WaterUniform>,
    keep: PuddleKeepInputs<'a>,
  ) -> [GraphTexture; 3] {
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

    // Sites are placed again whenever either map is drawn: the two are drawn on frames of their own, and sites placed
    // over a water map not yet drawn where the level's water has streamed in would stand under it.
    if self.map.is_due() || self.water.is_due() || self.is_fire_due {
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

    [lowest, puddles, water_depth]
  }

  /// Draws the surface where it is due, and places its lowest heights and sites from it and the water.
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
      fires: self.get_nearest_fires(Vec2::new(window.x, window.y)),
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

  /// The fires nearest a centre, as many as the sites' uniform holds, two a vector, far off where there are fewer.
  fn get_nearest_fires(&self, centre: Vec2) -> [Vec4; PuddleSitesUniform::FIRE_PAIRS] {
    let mut nearest: Vec<Vec2> = self.fires.clone();
    let mut pairs: [Vec4; PuddleSitesUniform::FIRE_PAIRS] =
      [Vec4::splat(PuddleSitesUniform::NO_FIRE); PuddleSitesUniform::FIRE_PAIRS];

    nearest.sort_by(|a, b| a.distance_squared(centre).total_cmp(&b.distance_squared(centre)));

    for (index, fire) in nearest.iter().take(PuddleSitesUniform::FIRE_PAIRS * 2).enumerate() {
      let pair: &mut Vec4 = &mut pairs[index / 2];

      if index % 2 == 0 {
        (pair.x, pair.y) = (fire.x, fire.y);
      } else {
        (pair.z, pair.w) = (fire.x, fire.y);
      }
    }

    pairs
  }
}
