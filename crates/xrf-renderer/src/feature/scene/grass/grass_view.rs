use xrf_math::glam::{IVec2, IVec4, Vec3};
use xrf_renderer_core::{
  FrameGraph, GraphBuffer, GraphBufferAccess, GraphColorAttachment, GraphDeclaration, GraphDepthAttachment,
  GraphTexture, StorageArray, StorageArrayMut, StorageValue, StorageValueMut, UniformBinding,
};

use crate::contract::feature::scene::render_grass_settings::RenderGrassSettings;
use crate::contract::report::applied::render_applied_grass::RenderAppliedGrass;
use crate::contract::report::applied::render_applied_report::RenderAppliedReport;
use crate::contract::report::scene::render_drawable_kind::RenderDrawableKind;
use crate::contract::report::scene::render_drawable_report::RenderDrawableReport;
use crate::feature::scene::drawable::casters::dynamic_casters::DynamicCasters;
use crate::feature::scene::drawable::casters::light_casters::LightCasters;
use crate::feature::scene::drawable::drawable_trace_instance::DrawableTraceInstance;
use crate::feature::scene::grass::build::grass_build::GrassBuild;
use crate::feature::scene::grass::build::grass_build_parameters::GrassBuildParameters;
use crate::feature::scene::grass::build::grass_build_size::GrassBuildSize;
use crate::feature::scene::grass::build::grass_planting::GrassPlanting;
use crate::feature::scene::grass::build::grass_ring::GrassRing;
use crate::feature::scene::grass::build::grass_sort_parameters::GrassSortParameters;
use crate::feature::scene::grass::cards::grass_card_handles::GrassCardHandles;
use crate::feature::scene::grass::cards::grass_card_shadow_parameters::GrassCardShadowParameters;
use crate::feature::scene::grass::cards::grass_cards::GrassCards;
use crate::feature::scene::grass::cards::grass_cards_parameters::GrassCardsParameters;
use crate::feature::scene::grass::cards::grass_shadow_casters::GrassShadowCasters;
use crate::feature::scene::grass::colour::grass_colour_parameters::GrassColourParameters;
use crate::feature::scene::grass::draw::grass_dispatch::GrassDispatch;
use crate::feature::scene::grass::draw::grass_draw_parameters::GrassDrawParameters;
use crate::feature::scene::grass::draw::grass_draws::GrassDraws;
use crate::feature::scene::grass::draw::grass_occlusion_parameters::GrassOcclusionParameters;
use crate::feature::scene::grass::draw::grass_wind_uniform::GrassWindUniform;
use crate::feature::scene::grass::grass_uniform::GrassUniform;
use crate::feature::scene::grass::grass_view_frame::GrassViewFrame;
use crate::feature::scene::grass::level::grass_level::GrassLevel;
use crate::feature::scene::grass::level::grass_level_parameters::GrassLevelParameters;
use crate::feature::scene::grass::level::grass_source::GrassSource;
use crate::feature::scene::grass::slots::grass_slot_light_parameters::GrassSlotLightParameters;
use crate::feature::scene::grass::slots::grass_slot_light_pass::GrassSlotLightPass;
use crate::feature::scene::grass::slots::grass_slot_light_uniform::GrassSlotLightUniform;
use crate::feature::scene::grass::trace::grass_trace_source::GrassTraceSource;
use crate::feature::scene::grass::trace::trace_grass_uniform::TraceGrassUniform;
use crate::feature::scene::grass::trace::traced_grass::TracedGrass;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::feature::weather::wet::puddles::grass_puddles_uniform::GrassPuddlesUniform;
use crate::frame::readback::stats_readback::StatsReadback;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::lighting::wind::foliage_motion::FoliageMotion;
use crate::lighting::wind::grass_wind::GrassWind;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::view::record::view_record::ViewRecord;
use crate::scene::static_scene::trace::static_trace::StaticTrace;

/// Metres a detail slot spans, `dm_slot_size`.
const SLOT_METERS: f32 = 2.0;

/// A level's grass as one view plants it: every frame in a ring around its camera, the ring caching what it planted,
/// and drawn into the G-buffer swaying in the view's wind. The ring and lists are built again when the settings outgrow
/// them, or need less than half; a density changed plants every slot again.
pub(crate) struct GrassView {
  build: Option<GrassBuild>,
  values: GrassUniform,
  wind: GrassWind,
  /// How the grass sways this frame.
  sway: GrassWindUniform,
  /// How last frame bent the grass, which this frame's bent tufts are measured from.
  bent: Option<GrassWindUniform>,
  /// This frame's puddle sites, and where they stand, which no tuft is planted in.
  puddles: Option<(wgpu::TextureView, GrassPuddlesUniform)>,
  /// The grass level, steps, jitter and slope limit the planting last ran with, a change of any of which plants every
  /// slot again.
  planted: Option<(u64, i32, u32, u32)>,
  /// Whether this frame plants and draws.
  is_drawn: bool,
  /// The cards standing for the grass in its shadows and in the water's every-pixel reflected rays.
  cards: Option<GrassCards>,
  /// Whether the view traces the cards, and the mask their instance carries (`GrassCards::SHADOW_MASK`,
  /// `GrassCards::REFLECTION_MASK`).
  is_card_traced: bool,
  card_mask: u8,
  /// Metres from the eye the sun cascades draw the cards to this frame, none where they draw none; traced cards may
  /// stand further out.
  card_cascade_reach: Option<f32>,
  /// Texels across the layers the sun's cascades draw the cards into.
  card_shadow_resolution: u32,
  /// The planting as a traced hit reads it, no models while none is drawn.
  trace: TraceGrassUniform,
  /// The cull's total, read back without waiting on the GPU.
  stats: StatsReadback,
  /// How many triangles the cards' tufts asked for, read back a frame or more late, which their room is sized to.
  card_demand: StatsReadback,
  /// What the slots' light view reads this frame, none while the view shows none.
  slot_light: Option<GrassSlotLightUniform>,
}

impl GrassView {
  pub(crate) fn new(device: &wgpu::Device) -> Self {
    Self {
      build: None,
      values: GrassUniform {
        generation: 0,
        ..Default::default()
      },
      wind: GrassWind::default(),
      sway: GrassWindUniform::default(),
      bent: None,
      puddles: None,
      planted: None,
      is_drawn: false,
      cards: None,
      is_card_traced: false,
      card_mask: 0,
      card_cascade_reach: None,
      card_shadow_resolution: 1,
      trace: TraceGrassUniform::default(),
      stats: StatsReadback::new(device),
      card_demand: StatsReadback::new(device),
      slot_light: None,
    }
  }

  /// Fits the planting to the settings and the camera, building the ring and lists again where the settings outgrow
  /// them, and the cards where the grass casts shadows, traced where the view traces its light and drawn into the sun's
  /// cascades where they shadow the frame.
  pub(crate) fn prepare(
    &mut self,
    device: &wgpu::Device,
    level: Option<&GrassLevel>,
    settings: &RenderGrassSettings,
    frame: &GrassViewFrame<'_>,
  ) {
    let GrassViewFrame {
      camera,
      discard_below,
      time,
      is_windy,
      strength,
      foliage,
      puddles,
      is_traced,
      is_reflected,
      is_reflection_held,
      cascade_reach,
      slot_value,
      benders,
    } = *frame;

    // Shown whether or not the grass is drawn: the slots stand without it.
    self.slot_light = slot_value.map(|value| GrassSlotLightUniform {
      grid: level.map_or(IVec4::ZERO, |level| IVec4::from_array(level.grid)),
      value: value as u32,
      _pad: [0; 3],
    });
    let wind: GrassWindUniform = self
      .wind
      .advance(time, FoliageMotion::of(is_windy), strength)
      .with_foliage(foliage)
      .with_alignment(settings.is_aligned)
      .with_bending((&settings.bending, camera.position, benders), self.bent.as_ref());

    self.bent = Some(wind);

    self.is_drawn = false;
    self.trace = TraceGrassUniform::default();

    // Off, it holds nothing: its ring and lists are made again, and every slot planted, once it is back.
    let Some(level) = level.filter(|level| settings.is_enabled && level.model_count > 0) else {
      self.release();

      return;
    };

    // The cards stand while the grass casts shadows or the water traces every pixel; traced cards always carry the
    // reflection bit.
    let is_shadow_traced: bool = is_traced && settings.is_shadowed;

    self.is_card_traced = is_shadow_traced || is_reflected;
    self.card_cascade_reach = cascade_reach.filter(|_| settings.is_shadowed);
    self.card_shadow_resolution = settings.shadow_resolution;
    self.card_mask = GrassCards::REFLECTION_MASK | if is_shadow_traced { GrassCards::SHADOW_MASK } else { 0 };

    // Made again where the radius or what their tufts ask wants them to hold another number of triangles; held for the
    // water's trace, never smaller than they stand, as what the cascades alone ask is less.
    let current: u32 = self.cards.as_ref().map_or(0, |cards| cards.capacity);
    let asked: u32 = GrassCards::get_capacity(current, self.card_demand.take()[0]);
    let capacity: u32 = if is_reflection_held { asked.max(current) } else { asked };

    if self.is_card_standing() {
      if self.cards.as_ref().is_none_or(|cards| cards.capacity != capacity) {
        self.cards = Some(GrassCards::new(device, capacity));
      }
    } else if !is_reflection_held {
      self.cards = None;
    }

    // `dm_current_size`, `dm_current_fade` and `d_size`, from `r__detail_radius` and `r__detail_density`.
    let reach: i32 = (settings.get_radius() / 4.0).floor() as i32 * 2;
    let density: f32 = Self::get_density(
      settings.density.clamp(0.1, 0.99),
      reach,
      GrassRing::of(camera),
      device.limits().max_storage_buffer_binding_size,
    );
    let steps: i32 = (SLOT_METERS / density).ceil() as i32;
    let jitter: f32 = density / 1.7;
    let wanted: GrassBuildSize = GrassBuildSize::wanted(
      reach.cast_unsigned(),
      ((steps + 1) * (steps + 1)).cast_unsigned(),
      device.limits().max_storage_buffer_binding_size,
    );

    if self.build.as_ref().is_none_or(|build| !build.size.is_fitting(&wanted)) {
      self.build = Some(GrassBuild::new(device, wanted));
      // A ring made anew holds nothing, so every slot is planted into it.
      self.planted = None;
    }

    // A slope's limit decides which tufts stand, and the scene's grass replaced holds other slots and models, so a
    // change of either plants every slot again too.
    let slope_limit: f32 = settings.slope_limit.clamp(0.0, 90.0).to_radians();
    let planted: (u64, i32, u32, u32) = (level.key, steps, jitter.to_bits(), slope_limit.to_bits());

    if self.planted != Some(planted) {
      self.planted = Some(planted);
      self.values.generation += 1;
    }

    let Some(build) = &self.build else {
      return;
    };
    let eye: Vec3 = Vec3::new(camera.position.x, camera.position.y, -camera.position.z);
    // Traced, the cards stand as far as their radius; drawn into the cascades alone, as far as those reach.
    let (card_reach, card_fade): (f32, f32) = GrassCards::get_reach(
      settings,
      if self.is_card_traced {
        None
      } else {
        self.card_cascade_reach
      },
    );

    self.values = GrassUniform {
      eye: eye.extend(if camera.is_orthographic() { 0.0 } else { 1.0 }),
      planes: camera.get_planes(),
      center: IVec2::new(
        (eye.x / SLOT_METERS + 0.5).floor() as i32,
        (eye.z / SLOT_METERS + 0.5).floor() as i32,
      ),
      reach,
      steps,
      grid: IVec4::from_array(level.grid),
      fade: 2.0 * reach as f32 - 0.5,
      jitter,
      height: settings.height,
      discard_below,
      per_cell: build.size.per_cell,
      bands: build.size.bands,
      capacity: build.size.capacity,
      model_count: level.model_count,
      tuft_reach: level.tuft_reach,
      slope_limit,
      card_reach,
      card_fade,
      card_slots: GrassCards::get_slots(card_reach).cast_signed(),
      card_thin_from: GrassCards::get_thin_from(self.is_card_traced),
      ..self.values
    };
    self.sway = wind;
    self.puddles = Some((puddles.0.clone(), puddles.1));
    self.is_drawn = true;
    self.trace = TraceGrassUniform {
      grid: self.values.grid,
      steps,
      fade: self.values.fade,
      height: settings.height,
      model_count: level.model_count,
      slope_limit,
      card_reach: if self.get_trace_instance().is_some() {
        GrassCards::get_whole_reach(settings)
      } else {
        0.0
      },
      _pad: [0.0; 2],
    };
  }

  /// Whether the cards stand for anything this frame: traced, drawn into the sun's cascades, or both.
  fn is_card_standing(&self) -> bool {
    self.is_card_traced || self.card_cascade_reach.is_some()
  }

  /// The cards as an instance of the view's own top level, where the view traces them this frame: for the grass's
  /// shadows, the water's reflected rays, or both.
  pub(crate) fn get_trace_instance(&self) -> Option<DrawableTraceInstance<'_>> {
    self
      .cards
      .as_ref()
      .filter(|_| self.is_drawn && self.is_card_traced)
      .and_then(|cards| cards.blas.as_ref())
      .map(|blas| DrawableTraceInstance {
        blas,
        custom_index: GrassCards::INSTANCE,
        mask: self.card_mask,
        // The cards stand in the renderer's space already.
        transform: StaticTrace::IDENTITY,
      })
  }

  /// Records what a traced hit reads of the grass this frame: each of the level's models' colour averaged, which a hit
  /// on grassed ground blends towards; the planting as the hit reads it; and the cards the frame stood.
  pub(crate) fn add_trace<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    GrassTraceSource { level, cards, empty }: GrassTraceSource<'a>,
  ) -> TracedGrass {
    let ViewRecord { passes, textures, .. } = record;
    let mut import = |label: &'static str, buffer: Option<&'a wgpu::Buffer>| -> GraphBuffer {
      bindings.import_buffer(&mut *graph, label, buffer.unwrap_or(empty))
    };
    let models: GraphBuffer = import("grass models", level.map(|level| &level.models));
    let colours: GraphBuffer = import("grass colours", level.map(|level| &level.colours));
    let grid: GraphBuffer = import("grass grid", level.map(|level| &level.cells));
    let slots: GraphBuffer = import("grass slots", level.map(|level| &level.slots));

    if let Some(level) = level {
      let parameters: GrassColourParameters = GrassColourParameters {
        grass_models: StorageArray::new(models),
        grass_colours: StorageArrayMut::new(colours),
      };
      let count: u32 = level.model_count;

      graph
        .add_compute_pass("grass colours")
        .parameters(&parameters)
        .record(move |context| passes.scene.grass_colours.record(context, &parameters, textures, count));
    }

    TracedGrass {
      grid,
      slots,
      models,
      colours,
      uniform: runtime.push_uniform(&self.trace),
      cards: cards.map_or_else(
        || bindings.import_buffer(&mut *graph, "grass card triangles", empty),
        |cards| cards.triangles,
      ),
    }
  }

  /// The spacing the tufts are planted at: `density`'s, or, a `ring` planted flat, as much wider as the lists need to
  /// hold every slot's within `reach`. A view through a lens keeps its spacing and loses its farthest bands where the
  /// lists run out, its least seen; a level map's tile must plant all of its ground alike.
  pub(crate) fn get_density(density: f32, reach: i32, ring: GrassRing, binding_limit: u64) -> f32 {
    if ring == GrassRing::Lens {
      return density;
    }

    let line: u64 = u64::from(reach.unsigned_abs()) * 2 + 1;
    let room: u64 = binding_limit / GrassBuildSize::ITEM_BYTES / line.saturating_mul(line).max(1);
    // A slot's candidates stand `steps + 1` a side, so the most that fit stand the root of the room less one apart.
    let steps: f32 = ((room as f32).sqrt().floor() - 1.0).max(1.0);

    density.max(SLOT_METERS / steps).min(0.99)
  }

  /// Metres from the camera the grass casts the sun's shadow to through its cascades this frame, none where it does
  /// not: as far as its cards stand, and no further than the cascades they are asked in.
  pub(crate) fn get_cascade_reach(&self) -> Option<f32> {
    self
      .card_cascade_reach
      .filter(|_| self.cards.is_some() && self.is_drawn)
      .map(|reach| self.values.card_reach.min(reach))
  }

  /// What the grass casts into the sun's cascades every frame: its cards, out to their reach; none where it casts none
  /// there.
  pub(crate) fn get_sun_casters(&self) -> Option<DynamicCasters> {
    self
      .get_cascade_reach()
      .map(|reach| GrassShadowCasters::get_sun_casters(reach, self.card_shadow_resolution))
  }

  /// What the grass casts into the local lights' faces: its cards, where they stand for the sun's cascades; none where
  /// they stand for none.
  pub(crate) fn get_light_casters(&self) -> Option<LightCasters> {
    self.get_cascade_reach().map(GrassShadowCasters::get_light_casters)
  }

  /// The cards of `level` as the cascades draw them, stood this frame (`cards`), where they do.
  pub(crate) fn get_shadow_casters<'a>(
    &'a self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    GrassSource { pass, level }: GrassSource<'a>,
    textures: &'a wgpu::BindGroup,
    cards: Option<GrassCardHandles>,
  ) -> Option<GrassShadowCasters<'a>> {
    self.cards.as_ref().filter(|_| self.card_cascade_reach.is_some())?;

    let (level, cards): (&'a GrassLevel, GrassCardHandles) = (level?, cards?);

    Some(GrassShadowCasters {
      pass,
      parameters: GrassCardShadowParameters {
        card_vertices: StorageArray::new(cards.vertices),
        card_triangles: StorageArray::new(cards.triangles),
        models: StorageArray::new(bindings.import_buffer(graph, "grass models", &level.models)),
      },
      textures,
      draw: cards.draw,
    })
  }

  /// Stands the cards of `level` about the eye, sizes the cascades' draw of them, and builds their structure where the
  /// view traces them; none where the grass casts no shadow.
  pub(crate) fn add_cards<'a>(
    &'a self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    GrassSource { pass, level }: GrassSource<'a>,
    planting: GrassPlanting,
  ) -> Option<GrassCardHandles> {
    let (Some(level), Some(build), Some(cards)) = (level, &self.build, self.cards.as_ref()) else {
      return None;
    };

    // Cards only held for the water's trace stand for nothing this frame.
    if !self.is_drawn || !self.is_card_standing() {
      return None;
    }

    let vertices: GraphBuffer = bindings.import_buffer(graph, "grass card vertices", &cards.vertices);
    let triangles: GraphBuffer = bindings.import_buffer(graph, "grass card triangles", &cards.triangles);
    let draw: GraphBuffer = bindings.import_buffer(graph, "grass card draw", &cards.draw);
    let count: GraphBuffer = bindings.import_buffer(graph, "grass card count", &cards.count);
    let parameters: GrassCardsParameters = GrassCardsParameters {
      positions: StorageArray::new(bindings.import_buffer(graph, "grass positions", &level.positions)),
      uvs: StorageArray::new(bindings.import_buffer(graph, "grass coordinates", &level.uvs)),
      indices: StorageArray::new(bindings.import_buffer(graph, "grass indices", &level.indices)),
      wind: planting.draw.wind,
      card_vertices: StorageArrayMut::new(vertices),
      card_triangles: StorageArrayMut::new(triangles),
      card_count: StorageValueMut::new(count),
      card_draw: StorageValueMut::new(draw),
    };
    let tufts: u32 = GrassCards::get_window_cells(self.values.card_slots.cast_unsigned()) * build.size.per_cell;

    graph
      .add_compute_pass("grass cards")
      .parameters(&planting.level)
      .parameters(&planting.build)
      .parameters(&parameters)
      .record(move |context| {
        pass.record_cards(
          context,
          &planting.level,
          &planting.build,
          &parameters,
          // Only the structure built over them reads the unused triangles, marked as none; the cascades draw the count.
          if self.is_card_traced { cards.capacity } else { 0 },
          tufts,
        );
      });

    // How many triangles the tufts asked for, past the room too, read back for the cards' room.
    graph
      .add_encoder_pass("grass card demand")
      .buffer(draw, GraphBufferAccess::StorageRead)
      .buffer(count, GraphBufferAccess::CopySource)
      .keep()
      .record(move |context| {
        let count: &wgpu::Buffer = context.get_buffer(count);

        self.card_demand.record(context.get_encoder(), count, 0);
      });

    let handles: GrassCardHandles = GrassCardHandles {
      vertices,
      triangles,
      draw,
    };

    let Some(blas) = cards.blas.as_ref().filter(|_| self.is_card_traced) else {
      return Some(handles);
    };

    graph
      .add_encoder_pass("grass cards build")
      .buffer(vertices, GraphBufferAccess::StorageRead)
      .keep()
      .record(move |context| {
        let size: wgpu::BlasTriangleGeometrySizeDescriptor = GrassCards::get_size(cards.capacity);
        let geometry: wgpu::BlasTriangleGeometry<'_> = wgpu::BlasTriangleGeometry {
          size: &size,
          vertex_buffer: context.get_buffer(vertices),
          first_vertex: 0,
          vertex_stride: 12,
          index_buffer: None,
          first_index: None,
          transform_buffer: None,
          transform_buffer_offset: None,
        };
        let entry: wgpu::BlasBuildEntry<'_> = wgpu::BlasBuildEntry {
          blas,
          geometry: wgpu::BlasGeometries::TriangleGeometries(vec![geometry]),
        };

        context
          .get_encoder()
          .build_acceleration_structures(std::iter::once(&entry), std::iter::empty());
      });

    Some(handles)
  }

  /// Declares the slots' light view where the view shows it: each drawn pixel's slot value of `level` written over
  /// `light`, nothing where no slot is planted or the level has no grass.
  pub(crate) fn add_slot_light<'a>(
    &self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    ViewRecord {
      passes, view, handles, ..
    }: ViewRecord<'a>,
    level: Option<&'a GrassLevel>,
    light: GraphTexture,
  ) {
    let Some(uniform) = &self.slot_light else {
      return;
    };
    let pass: &'a GrassSlotLightPass = &passes.scene.grass_slot_light;
    let empty: &'a wgpu::Buffer = pass.get_empty();
    let parameters: GrassSlotLightParameters = GrassSlotLightParameters {
      depth_target: handles.depth,
      grid: StorageArray::new(bindings.import_buffer(
        &mut *graph,
        "grass grid",
        level.map_or(empty, |level| &level.cells),
      )),
      slot_records: StorageArray::new(bindings.import_buffer(
        &mut *graph,
        "grass slots",
        level.map_or(empty, |level| &level.slots),
      )),
      slot_light: runtime.push_uniform(uniform),
    };

    graph
      .add_raster_pass("grass slot light")
      .parameters(&parameters)
      .color(GraphColorAttachment::new(light, wgpu::LoadOp::Load))
      .record(move |context| pass.record(context, view, &parameters));
  }

  /// The planting as a traced hit reads it this frame.
  pub(crate) fn get_trace_uniform(&self) -> &TraceGrassUniform {
    &self.trace
  }

  /// What the ring's slots are planted under, moved each time every slot is planted again.
  #[cfg(test)]
  pub(crate) fn get_generation(&self) -> u32 {
    self.values.generation
  }

  /// Triangles the cards hold at most, none where none are kept.
  #[cfg(test)]
  pub(crate) fn get_card_capacity(&self) -> Option<u32> {
    self.cards.as_ref().map(|cards| cards.capacity)
  }

  /// Writes into `applied` the grass as planted by `settings`, none where none is.
  pub(crate) fn describe(&self, applied: &mut RenderAppliedReport, settings: &RenderGrassSettings) {
    applied.grass = self.get_applied(settings);
  }

  fn get_applied(&self, settings: &RenderGrassSettings) -> Option<RenderAppliedGrass> {
    let build = self.build.as_ref().filter(|_| self.is_drawn)?;
    let line: u32 = self.values.reach.cast_unsigned() * 2 + 1;
    let cells: u32 = line * line;
    let candidates: u32 = ((self.values.steps + 1) * (self.values.steps + 1)).cast_unsigned();

    Some(RenderAppliedGrass {
      radius: self.values.reach as f32 * SLOT_METERS,
      density: settings.density.clamp(0.1, 0.99),
      height: settings.height,
      tufts: build.size.capacity.min(cells.saturating_mul(build.size.per_cell)),
      wanted: cells.saturating_mul(candidates),
    })
  }

  /// Asks for the cull's total and the cards' demand copied out with the frame just submitted.
  pub(crate) fn request_stats(&self) {
    self.stats.request();
    self.card_demand.request();
  }

  /// Drops the copies made with a frame that was never submitted.
  pub(crate) fn abandon_stats(&self) {
    self.stats.abandon();
    self.card_demand.abandon();
  }

  /// What a recent frame drew: the cull's latest total read back, and the most the lists hold.
  pub(crate) fn take_report(&mut self) -> RenderDrawableReport {
    let [drawn, ..] = self.stats.take();

    RenderDrawableReport {
      kind: RenderDrawableKind::Grass,
      drawn,
      capacity: self
        .build
        .as_ref()
        .filter(|_| self.is_drawn)
        .map_or(0, |build| build.size.capacity),
    }
  }

  /// Plants the frame's grass of `level` where it is drawn: the ring's stale cells, ahead of the frame's depth. Answers
  /// what the frame's cull, cards and draw bind of it.
  pub(crate) fn add_planting<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    GrassSource { pass, level }: GrassSource<'a>,
  ) -> Option<GrassPlanting> {
    let (Some(level), Some(build), Some((puddles, puddle_window))) = (level, &self.build, &self.puddles) else {
      return None;
    };

    if !self.is_drawn {
      return None;
    }

    let puddle_sites: GraphTexture = bindings.import_view(graph, "grass puddles", puddles);
    let mut import = |label: &'static str, buffer: &'a wgpu::Buffer| bindings.import_buffer(graph, label, buffer);
    let models: GraphBuffer = import("grass models", &level.models);
    let counts: GraphBuffer = import("grass counts", &level.counts);
    let args: GraphBuffer = import("grass draw arguments", &level.args);
    let sorted: GraphBuffer = import("grass sorted", &build.sorted);
    let wind: UniformBinding<GrassWindUniform> = runtime.push_uniform(&self.sway);
    let planting: GrassPlanting = GrassPlanting {
      level: GrassLevelParameters {
        grid: StorageArray::new(import("grass grid", &level.cells)),
        slot_records: StorageArray::new(import("grass slots", &level.slots)),
        bins: StorageArray::new(import("grass bins", &level.bins)),
        triangles: StorageArray::new(import("grass triangles", &level.triangles)),
        dither: StorageValue::new(import("grass dither", &level.dither)),
        models: StorageArray::new(models),
        counts: StorageArrayMut::new(counts),
        cursors: StorageArrayMut::new(import("grass cursors", &level.cursors)),
        args: StorageArrayMut::new(args),
      },
      build: GrassBuildParameters {
        keys: StorageArrayMut::new(import("grass keys", &build.keys)),
        shapes: StorageArrayMut::new(import("grass cell shapes", &build.shapes)),
        cached: StorageArrayMut::new(import("grass cached tufts", &build.cached)),
        band_counts: StorageArrayMut::new(import("grass band counts", &build.band_counts)),
        schedule: StorageValueMut::new(import("grass schedule", &build.schedule)),
        planted: StorageArrayMut::new(import("grass planted", &build.planted)),
        planted_models: StorageArrayMut::new(import("grass planted models", &build.planted_models)),
        sorted: StorageArrayMut::new(sorted),
        params: runtime.push_uniform(&self.values),
        puddles: puddle_sites,
        puddle_window: runtime.push_uniform(puddle_window),
      },
      sort: GrassSortParameters {
        sort_dispatch: StorageValueMut::new(import("grass sort dispatch", &build.sort_dispatch)),
      },
      draw: GrassDrawParameters {
        sorted: StorageArray::new(sorted),
        models: StorageArray::new(models),
        wind,
      },
      args,
      counts,
    };
    let dispatch: GrassDispatch = self.get_dispatch(level, build);

    graph
      .add_compute_pass("grass planting")
      .parameters(&planting.level)
      .parameters(&planting.build)
      .record(move |context| {
        pass.record_plant(context, &planting.level, &planting.build, dispatch);
      });

    Some(planting)
  }

  /// Culls what the ring holds by the view and the frame's depth `occlusion`, into the draw arguments the planting
  /// answered, then copies its total out for reading back: an effect the graph cannot see.
  pub(crate) fn add_cull<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    GrassSource { pass, level }: GrassSource<'a>,
    planting: GrassPlanting,
    occlusion: GrassOcclusionParameters,
  ) {
    let (Some(level), Some(build)) = (level, &self.build) else {
      return;
    };
    let dispatch: GrassDispatch = self.get_dispatch(level, build);
    let counts: GraphBuffer = planting.counts;

    graph
      .add_compute_pass("grass cull")
      .parameters(&planting.level)
      .parameters(&planting.build)
      .parameters(&occlusion)
      .parameters(&planting.sort)
      .record(move |context| {
        pass.record_cull(
          context,
          &planting.level,
          &planting.build,
          &planting.sort,
          &occlusion,
          dispatch,
        );
      });
    graph
      .add_encoder_pass("grass stats")
      .buffer(counts, GraphBufferAccess::CopySource)
      .keep()
      .record(move |context| {
        let counts: &wgpu::Buffer = context.get_buffer(counts);

        self
          .stats
          .record(context.get_encoder(), counts, u64::from(level.model_count) * 4);
      });
  }

  /// What the planting and the cull dispatch over: the ring's cells, its bands, the models and the items.
  fn get_dispatch(&self, level: &GrassLevel, build: &GrassBuild) -> GrassDispatch {
    let line: u32 = self.values.reach.cast_unsigned() * 2 + 1;

    GrassDispatch {
      cells: line * line,
      bands: build.size.bands,
      models: level.model_count,
      capacity: build.size.capacity,
    }
  }

  /// Declares the draw of what the frame planted (`planting`) into the G-buffer.
  pub(crate) fn add_draw<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    GrassSource { pass, level }: GrassSource<'a>,
    targets: ViewTargetHandles,
    planting: GrassPlanting,
    view: &'a ViewBinding,
    textures: &'a wgpu::BindGroup,
  ) {
    let Some(level) = level else {
      return;
    };

    targets
      .get_gbuffer()
      .into_iter()
      .fold(graph.add_raster_pass("grass"), |builder, texture| {
        builder.color(GraphColorAttachment::new(texture, wgpu::LoadOp::Load))
      })
      .depth(GraphDepthAttachment::new(targets.depth, wgpu::LoadOp::Load))
      .buffer(planting.args, GraphBufferAccess::Indirect)
      .parameters(&planting.draw)
      .record(move |context| {
        pass.record_draw(
          context,
          view,
          &planting.draw,
          textures,
          &GrassDraws {
            positions: &level.positions,
            uvs: &level.uvs,
            indices: &level.indices,
            args: &level.args,
            models: level.model_count,
          },
        );
      });
  }
}

impl ViewFeature for GrassView {
  fn release(&mut self) {
    self.build = None;
    self.puddles = None;
    self.planted = None;
    self.cards = None;
  }

  /// Its motion restarted, the engine's sway starts again from nothing, as at a view's first frame; a cut leaves it,
  /// which follows the time and not the camera. Either forgets last frame's benders, the camera's among them, so a
  /// bent tuft is not moved from where it stood before the jump.
  fn restart(&mut self, restart: ViewRestart) {
    if restart == ViewRestart::Motion {
      self.wind = GrassWind::default();
    }

    self.bent = None;
  }
}
