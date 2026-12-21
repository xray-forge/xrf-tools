use xrf_renderer_core::{
  FrameGraph, GraphBuffer, GraphBufferAccess, GraphColorAttachment, GraphDeclaration, GraphDepthAttachment,
  GraphTexture, StorageArray, StorageArrayMut, StorageValue, StorageValueMut, UniformBinding,
};

use crate::feature::scene::grass::build::grass_build::GrassBuild;
use crate::feature::scene::grass::build::grass_planting::GrassPlanting;
use crate::feature::scene::grass::build::grass_planting_parameters::GrassPlantingParameters;
use crate::feature::scene::grass::build::grass_ring_parameters::GrassRingParameters;
use crate::feature::scene::grass::build::grass_sort_parameters::GrassSortParameters;
use crate::feature::scene::grass::colour::grass_colour_parameters::GrassColourParameters;
use crate::feature::scene::grass::draw::grass_dispatch::GrassDispatch;
use crate::feature::scene::grass::draw::grass_draw_parameters::GrassDrawParameters;
use crate::feature::scene::grass::draw::grass_draws::GrassDraws;
use crate::feature::scene::grass::draw::grass_occlusion_parameters::GrassOcclusionParameters;
use crate::feature::scene::grass::draw::grass_wind_uniform::GrassWindUniform;
use crate::feature::scene::grass::grass_view::GrassView;
use crate::feature::scene::grass::level::grass_level::GrassLevel;
use crate::feature::scene::grass::level::grass_source::GrassSource;
use crate::feature::scene::grass::slots::grass_slot_light_parameters::GrassSlotLightParameters;
use crate::feature::scene::grass::slots::grass_slot_light_pass::GrassSlotLightPass;
use crate::feature::scene::grass::trace::grass_trace_source::GrassTraceSource;
use crate::feature::scene::grass::trace::traced_grass::TracedGrass;
use crate::feature::view::record::view_record::ViewRecord;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::pass::view::view_binding::ViewBinding;

impl GrassView {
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
      ring: GrassRingParameters {
        models: StorageArray::new(models),
        keys: StorageArrayMut::new(import("grass keys", &build.keys)),
        shapes: StorageArrayMut::new(import("grass cell shapes", &build.shapes)),
        cached: StorageArrayMut::new(import("grass cached tufts", &build.cached)),
        params: runtime.push_uniform(&self.values),
        puddles: puddle_sites,
        puddle_window: runtime.push_uniform(puddle_window),
      },
      planting: GrassPlantingParameters {
        grid: StorageArray::new(import("grass grid", &level.cells)),
        slot_records: StorageArray::new(import("grass slots", &level.slots)),
        bins: StorageArray::new(import("grass bins", &level.bins)),
        triangles: StorageArray::new(import("grass triangles", &level.triangles)),
        dither: StorageValue::new(import("grass dither", &level.dither)),
        counts: StorageArrayMut::new(counts),
        cursors: StorageArrayMut::new(import("grass cursors", &level.cursors)),
        args: StorageArrayMut::new(args),
        band_counts: StorageArrayMut::new(import("grass band counts", &build.band_counts)),
        schedule: StorageValueMut::new(import("grass schedule", &build.schedule)),
        planted: StorageArrayMut::new(import("grass planted", &build.planted)),
        planted_models: StorageArrayMut::new(import("grass planted models", &build.planted_models)),
        sorted: StorageArrayMut::new(sorted),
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
      .parameters(&planting.ring)
      .parameters(&planting.planting)
      .record(move |context| {
        pass.record_plant(context, &planting.ring, &planting.planting, dispatch);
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
      .parameters(&planting.ring)
      .parameters(&planting.planting)
      .parameters(&occlusion)
      .parameters(&planting.sort)
      .record(move |context| {
        pass.record_cull(
          context,
          &planting.ring,
          &planting.planting,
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
        pass.record_draw(context, view, &planting.draw, textures, &Self::get_draws(level));
      });
  }

  /// Declares the grass's part of the quad overdraw: what the frame planted replayed over the view's depth into
  /// `triangle_ids`, each pixel the grass shows the tuft's triangle shading it.
  pub(crate) fn add_triangle_ids<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    GrassSource { pass, level }: GrassSource<'a>,
    planting: GrassPlanting,
    ViewRecord {
      view,
      textures,
      handles,
      ..
    }: ViewRecord<'a>,
    triangle_ids: GraphTexture,
  ) {
    let Some(level) = level else {
      return;
    };

    graph
      .add_raster_pass("grass triangle ids")
      .color(GraphColorAttachment::new(triangle_ids, wgpu::LoadOp::Load))
      .depth(GraphDepthAttachment::new_read_only(handles.depth))
      .buffer(planting.args, GraphBufferAccess::Indirect)
      .parameters(&planting.draw)
      .record(move |context| {
        pass.record_triangle_ids(context, view, &planting.draw, textures, &Self::get_draws(level));
      });
  }

  /// The level's models' tufts and their draw arguments, one draw a model.
  fn get_draws(level: &GrassLevel) -> GrassDraws<'_> {
    GrassDraws {
      positions: &level.positions,
      uvs: &level.uvs,
      indices: &level.indices,
      args: &level.args,
      models: level.model_count,
    }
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
}
