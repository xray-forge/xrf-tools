use xrf_renderer_contract::RenderGrassSettings;
use xrf_renderer_core::{
  FrameGraph, GraphBuffer, GraphBufferAccess, GraphDeclaration, StorageArray, StorageArrayMut, StorageValueMut,
};

use crate::feature::scene::drawable::casters::dynamic_casters::DynamicCasters;
use crate::feature::scene::drawable::casters::light_casters::LightCasters;
use crate::feature::scene::drawable::drawable_trace_instance::DrawableTraceInstance;
use crate::feature::scene::grass::build::grass_planting::GrassPlanting;
use crate::feature::scene::grass::cards::grass_card_dispatch::GrassCardDispatch;
use crate::feature::scene::grass::cards::grass_card_handles::GrassCardHandles;
use crate::feature::scene::grass::cards::grass_card_layout::GrassCardLayout;
use crate::feature::scene::grass::cards::grass_card_shadow_parameters::GrassCardShadowParameters;
use crate::feature::scene::grass::cards::grass_cards::GrassCards;
use crate::feature::scene::grass::cards::grass_cards_parameters::GrassCardsParameters;
use crate::feature::scene::grass::cards::grass_shadow_casters::GrassShadowCasters;
use crate::feature::scene::grass::grass_view::GrassView;
use crate::feature::scene::grass::grass_view_frame::GrassViewFrame;
use crate::feature::scene::grass::level::grass_level::GrassLevel;
use crate::feature::scene::grass::level::grass_source::GrassSource;
use crate::scene::static_scene::trace::static_trace::StaticTrace;

impl GrassView {
  /// Fits the cards to what reads them this frame, making them again where the radius or what their tufts ask wants them
  /// to hold another number of triangles, and dropping them where they stand for nothing.
  pub(super) fn fit_cards(
    &mut self,
    device: &wgpu::Device,
    settings: &RenderGrassSettings,
    frame: &GrassViewFrame<'_>,
  ) {
    let GrassViewFrame {
      is_traced,
      is_reflected,
      is_reflection_held,
      cascade_reach,
      ..
    } = *frame;
    // The cards stand while the grass casts shadows or the water traces every pixel; traced cards always carry the
    // reflection bit.
    let is_shadow_traced: bool = is_traced && settings.is_casting();

    self.is_card_traced = is_shadow_traced || is_reflected;
    self.card_cascade_reach = cascade_reach.filter(|_| settings.is_casting());
    self.card_mask = GrassCards::REFLECTION_MASK | if is_shadow_traced { GrassCards::SHADOW_MASK } else { 0 };

    // Held for the water's trace, never smaller than they stand, as what the cascades alone ask is less.
    let current: u32 = self.cards.as_ref().map_or(0, |cards| cards.capacity);
    let asked: u32 = GrassCards::get_capacity(current, self.card_demand.take()[0]);
    let capacity: u32 = if is_reflection_held { asked.max(current) } else { asked };

    if self.is_card_standing() {
      if self.cards.as_ref().is_none_or(|cards| cards.capacity != capacity) {
        self.cards = Some(GrassCards::new(device, capacity));
        self.card_build.forget();
      }
    } else if !is_reflection_held {
      self.cards = None;
    }
  }

  /// Sizes the cards' window to the cells within their reach this frame and decides whether they are laid out and their
  /// structure built anew or refit (`GrassCardBuild`).
  pub(super) fn lay_out_cards(&mut self, device: &wgpu::Device) {
    let (is_standing, is_traced): (bool, bool) = (self.is_card_standing(), self.is_card_traced);
    let Some(cards) = self.cards.as_mut().filter(|_| is_standing) else {
      self.card_build.forget();

      return;
    };
    let cells: u32 = GrassCards::get_window_cells(self.values.card_slots.cast_unsigned());
    let line: u32 = self.values.reach.cast_unsigned() * 2 + 1;
    let layout: GrassCardLayout = GrassCardLayout {
      slot: GrassCardLayout::get_slot(self.values.eye.truncate()),
      generation: self.values.generation,
      ring_reach: self.values.reach,
      reach: self.values.card_reach,
    };

    let is_refit: bool = is_traced && cards.blas.is_some();

    cards.fit_window(device, cells, cells * self.values.per_cell);
    self
      .card_build
      .advance(layout, is_refit, (line * line).div_ceil(self.values.budget));
    self.values.card_lead = if is_refit { GrassCardLayout::get_lead() } else { 0.0 };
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
      .map(|reach| GrassShadowCasters::get_sun_casters(reach, self.trace.shadow_strength))
  }

  /// What the grass casts into the local lights' faces: its cards, where they stand for the sun's cascades; none where
  /// they stand for none.
  pub(crate) fn get_light_casters(&self) -> Option<LightCasters> {
    self
      .get_cascade_reach()
      .map(|reach| GrassShadowCasters::get_light_casters(reach, self.trace.shadow_strength))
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
      card_cells: StorageArrayMut::new(bindings.import_buffer(graph, "grass card cells", &cards.cells)),
      card_firsts: StorageArrayMut::new(bindings.import_buffer(graph, "grass card firsts", &cards.firsts)),
      card_tufts: StorageArrayMut::new(bindings.import_buffer(graph, "grass card tufts", &cards.tufts)),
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
          GrassCardDispatch {
            is_laid_out: self.card_build.is_rebuilt(),
            cells: GrassCards::get_window_cells(self.values.card_slots.cast_unsigned()),
            is_cleared: self.is_card_traced,
            triangles: cards.capacity,
            tufts,
          },
        );
      });

    self.add_card_demand(graph, draw, count);

    let handles: GrassCardHandles = GrassCardHandles {
      vertices,
      triangles,
      draw,
    };

    if let Some(blas) = cards.blas.as_ref().filter(|_| self.is_card_traced) {
      Self::add_cards_build(graph, blas, vertices, cards.capacity, self.card_build.get_update_mode());
    }

    Some(handles)
  }

  /// Copies out how many triangles the tufts asked for, past the room too, once the cards' pass counted them: the cards'
  /// room is sized to it a frame or more late.
  fn add_card_demand<'a>(&'a self, graph: &mut FrameGraph<'a>, draw: GraphBuffer, count: GraphBuffer) {
    graph
      .add_encoder_pass("grass card demand")
      .buffer(draw, GraphBufferAccess::StorageRead)
      .buffer(count, GraphBufferAccess::CopySource)
      .keep()
      .record(move |context| {
        let count: &wgpu::Buffer = context.get_buffer(count);

        self.card_demand.record(context.get_encoder(), count, 0);
      });
  }

  /// Builds the structure of the cards stood this frame over the `triangles` they hold, anew or refit in place as
  /// `update_mode` asks.
  fn add_cards_build<'a>(
    graph: &mut FrameGraph<'a>,
    blas: &'a wgpu::Blas,
    vertices: GraphBuffer,
    triangles: u32,
    update_mode: wgpu::AccelerationStructureUpdateMode,
  ) {
    graph
      .add_encoder_pass("grass cards build")
      .buffer(vertices, GraphBufferAccess::StorageRead)
      .keep()
      .record(move |context| {
        let size: wgpu::BlasTriangleGeometrySizeDescriptor = GrassCards::get_size(triangles);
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
          update_mode,
          geometry: wgpu::BlasGeometries::TriangleGeometries(vec![geometry]),
        };

        context
          .get_encoder()
          .build_acceleration_structures(std::iter::once(&entry), std::iter::empty());
      });
  }

  /// Whether the cards stand for anything this frame: traced, drawn into the sun's cascades, or both.
  fn is_card_standing(&self) -> bool {
    self.is_card_traced || self.card_cascade_reach.is_some()
  }
}
