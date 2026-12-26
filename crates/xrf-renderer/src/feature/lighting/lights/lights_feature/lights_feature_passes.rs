use xrf_renderer_core::{
  FrameGraph, GraphBuffer, GraphBufferAccess, GraphColorAttachment, GraphDeclaration, GraphTexture,
  GraphTextureDescriptor, StorageArray, StorageArrayMut, UniformBinding,
};

use crate::feature::lighting::lights::contact::light_contact::LightContact;
use crate::feature::lighting::lights::contact::light_contact_parameters::LightContactParameters;
use crate::feature::lighting::lights::draw::light_buffers::LightBuffers;
use crate::feature::lighting::lights::draw::light_draw_inputs::LightDrawInputs;
use crate::feature::lighting::lights::draw::lights_draw::LightsDraw;
use crate::feature::lighting::lights::lights_feature::LightsFeature;
use crate::feature::lighting::lights::lights_parameters::LightsParameters;
use crate::feature::lighting::lights::lights_pass::LightsPass;
use crate::feature::lighting::lights::tiles::light_tile_list::LightTileList;
use crate::feature::lighting::lights::tiles::light_tile_list_parameters::LightTileListParameters;
use crate::feature::lighting::lights::tracing::light_trace_bindings::LightTraceBindings;
use crate::feature::lighting::lights::tracing::light_trace_uniform::LightTraceUniform;
use crate::feature::lighting::lights::tracing::light_tracing_parameters::LightTracingParameters;
use crate::feature::lighting::lights::visibility::light_binning_parameters::LightBinningParameters;
use crate::feature::lighting::lights::visibility::light_shadowing_parameters::LightShadowingParameters;
use crate::feature::lighting::lights::visibility::light_visibility_parameters::LightVisibilityParameters;
use crate::feature::tracing::view_tlas::traced_scene::TracedScene;
use crate::feature::view::record::view_record::ViewRecord;
use crate::pass::level_passes::LevelPasses;

impl LightsFeature {
  /// Adds the passes that clear the overflow words and, while any light is in view, bin the records into the clusters
  /// and list the tiles they may reach.
  ///
  /// Returns the lights' buffers in the graph.
  pub(crate) fn add_binning_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
  ) -> LightBuffers {
    let passes: LevelPasses<'a> = record.passes;
    let buffers: LightBuffers = LightBuffers {
      counts: bindings.import_buffer(graph, "light cluster counts", &self.counts),
      records: bindings.import_buffer(graph, "light records", &self.record_buffer),
      items: bindings.import_buffer(graph, "light cluster items", &self.items),
      uniform: runtime.push_uniform(&self.uniform),
      tiles: LightTileList::new(graph, record.handles.size),
    };
    let counts: GraphBuffer = buffers.counts;

    graph
      .add_encoder_pass("light overflow clear")
      .buffer(counts, GraphBufferAccess::CopyDestination)
      .record(move |context| self.clear_overflow(context.get_encoder()));

    if self.count > 0 {
      let parameters: LightBinningParameters = LightBinningParameters {
        records: StorageArray::new(buffers.records),
        counts: StorageArrayMut::new(buffers.counts),
        items: StorageArrayMut::new(buffers.items),
        lights: buffers.uniform,
      };

      graph
        .add_compute_pass("light binning")
        .parameters(&parameters)
        .record(move |context| passes.lighting.lights.record_binning(context, &parameters));

      Self::add_tile_list_pass(GraphDeclaration::new(graph, bindings, runtime), record, buffers);
    }

    buffers
  }

  /// Lists the tiles of the frame the binned lights may reach, from an empty list.
  fn add_tile_list_pass<'a>(
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    ViewRecord {
      passes, view, handles, ..
    }: ViewRecord<'a>,
    LightBuffers {
      counts, uniform, tiles, ..
    }: LightBuffers,
  ) {
    tiles.add_reset(
      GraphDeclaration::new(&mut *graph, bindings, runtime),
      passes.lighting.lights.get_tile_reset(),
    );

    let parameters: LightTileListParameters = LightTileListParameters {
      depth_target: handles.depth,
      counts: StorageArray::new(counts),
      lights: uniform,
      light_tiles_out: StorageArrayMut::new(tiles.tiles),
      light_tile_args_out: StorageArrayMut::new(tiles.args),
    };

    graph
      .add_compute_pass("light tile list")
      .parameters(&parameters)
      .record(move |context| {
        passes
          .lighting
          .lights
          .record_tile_list(context, view, &parameters, handles.size);
      });
  }

  /// Adds every light in view to the light target, over the sun; adds nothing while none is in view.
  ///
  /// Unless the lights are traced, contact shadows are first marched towards each texel's `contact_lights` strongest at
  /// half the frame's size. The share of each light every pixel sees is then traced through `traced`, or read from the
  /// shadow `atlas` and the contact shadows; this is skipped when no light in view is shadowed and none was marched. At
  /// the anchored levels the lights also light the water film of wet surfaces. Each pass runs over the listed tiles
  /// alone.
  pub(crate) fn add_draw_passes<'a>(
    &self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    inputs: LightDrawInputs<'a>,
  ) {
    if self.count == 0 {
      return;
    }

    let ViewRecord {
      passes,
      view,
      textures,
      handles: targets,
      lit,
      ..
    } = record;
    let LightDrawInputs {
      atlas,
      buffers,
      wet,
      contact,
      traced,
      noise_frame,
      ..
    } = inputs;
    // Traced rays find what the contact shadows would, so none are marched.
    let contact_lights: u32 = if traced.is_some() { 0 } else { inputs.contact_lights };
    let parameters: LightsParameters<'a> = LightsParameters {
      albedo_target: targets.albedo,
      normal_target: targets.normal,
      material_target: targets.material,
      depth_target: targets.depth,
      material_lut: lit.material_lut,
      brdf_table: lit.brdf_table,
      lut_sampler: lit.lut_sampler,
      records: StorageArray::new(buffers.records),
      counts: StorageArray::new(buffers.counts),
      items: StorageArray::new(buffers.items),
      lights: buffers.uniform,
      contact,
      wet_surface: wet.surface,
      wet_reach: wet.reach,
    };
    let marched: Option<LightContactParameters> = (contact_lights > 0)
      .then(|| Self::add_contact_pass(&mut *graph, record, parameters, buffers.tiles, contact_lights));
    let light_threshold: GraphTexture = marched.map_or(targets.nothing, |marched| marched.light_threshold_out);
    let light_visibility: GraphTexture = match traced {
      _ if marched.is_none() && !self.is_any_shadowed() => {
        bindings.import_view(&mut *graph, "light visibility none", &passes.stand_ins.layers)
      }
      Some(traced) => {
        let light_trace: UniformBinding<LightTraceUniform> = runtime.push_uniform(&LightTraceUniform::new(noise_frame));

        Self::add_tracing_pass(&mut *graph, record, parameters, buffers.tiles, traced, light_trace)
      }
      None => {
        let light_contact: GraphTexture = marched.map_or_else(
          || bindings.import_view(&mut *graph, "light contact none", &passes.stand_ins.whole_layers),
          |marched| marched.light_contact_out,
        );
        let shadowing: LightShadowingParameters<'a> = LightShadowingParameters {
          shadow_atlas: bindings.import_view(&mut *graph, "light shadow atlas", atlas.view),
          shadow_translucents: bindings.import_view(&mut *graph, "light shadow translucent atlas", atlas.translucents),
          shadow_sampler: atlas.sampler,
          light_contact,
          light_threshold,
          light_visibility_out: Self::create_visibility(&mut *graph, targets.size),
        };

        Self::add_visibility_pass(
          &mut *graph,
          record,
          parameters,
          buffers.tiles,
          shadowing,
          LightContact::of(marched.is_some()),
        )
      }
    };
    let visibility: LightVisibilityParameters = LightVisibilityParameters {
      light_visibility,
      light_threshold,
    };

    let is_split: bool = targets.specular.is_some();
    let mut pass = graph
      .add_raster_pass("lights")
      .parameters(&parameters)
      .parameters(&visibility)
      .parameters(&buffers.tiles.to_read())
      .buffer(buffers.tiles.args, GraphBufferAccess::Indirect)
      .color(GraphColorAttachment::new(targets.light, wgpu::LoadOp::Load));

    if let Some(specular) = targets.specular {
      pass = pass.color(GraphColorAttachment::new(specular, wgpu::LoadOp::Load));
    }

    pass.record(move |context| {
      passes.lighting.lights.record_draw(
        context,
        view,
        &parameters,
        &visibility,
        textures,
        LightsDraw {
          tiles: buffers.tiles,
          contact: LightContact::of(marched.is_some()),
          is_split,
        },
      );
    });
  }

  /// Adds the march of contact shadows towards each texel's `contact_lights` strongest lights, at half the frame's
  /// size, and returns its outputs.
  fn add_contact_pass<'a>(
    graph: &mut FrameGraph<'a>,
    ViewRecord {
      passes, view, handles, ..
    }: ViewRecord<'a>,
    parameters: LightsParameters<'a>,
    tiles: LightTileList,
    contact_lights: u32,
  ) -> LightContactParameters {
    let (width, height) = handles.size;
    let size: (u32, u32) = (width.div_ceil(2), height.div_ceil(2));
    let marching: LightContactParameters = LightContactParameters {
      light_contact_out: graph.create_texture(
        GraphTextureDescriptor::new_2d("light contact", size.0, size.1, LightsPass::CONTACT_FORMAT)
          .with_array_layer_count(contact_lights.div_ceil(LightsPass::CONTACT_LAYER_SLOTS)),
      ),
      light_threshold_out: graph.create_texture(GraphTextureDescriptor::new_2d(
        "light threshold",
        size.0,
        size.1,
        LightsPass::THRESHOLD_FORMAT,
      )),
    };

    graph
      .add_compute_pass("light contact")
      .parameters(&parameters)
      .parameters(&marching)
      .parameters(&tiles.to_read())
      .buffer(tiles.args, GraphBufferAccess::Indirect)
      .record(move |context| {
        passes
          .lighting
          .lights
          .record_contact(context, view, &parameters, &marching, tiles);
      });

    marching
  }

  /// Adds the trace of how much of each shadowed light every pixel sees, and returns its target.
  fn add_tracing_pass<'a>(
    graph: &mut FrameGraph<'a>,
    ViewRecord {
      passes, view, handles, ..
    }: ViewRecord<'a>,
    parameters: LightsParameters<'a>,
    tiles: LightTileList,
    TracedScene { trace, textures }: TracedScene<'a>,
    light_trace: UniformBinding<LightTraceUniform>,
  ) -> GraphTexture {
    let tracing: LightTracingParameters = LightTracingParameters {
      light_trace,
      light_visibility_out: Self::create_visibility(&mut *graph, handles.size),
    };

    graph
      .add_compute_pass("light tracing")
      .parameters(&parameters)
      .parameters(&tracing)
      .parameters(&trace)
      .parameters(&tiles.to_read())
      .buffer(tiles.args, GraphBufferAccess::Indirect)
      .record(move |context| {
        passes.lighting.lights.record_tracing(
          context,
          view,
          &parameters,
          LightTraceBindings {
            tracing: &tracing,
            trace: &trace,
            textures,
          },
          tiles,
        );
      });

    tracing.light_visibility_out
  }

  /// Adds the pass that finds how much of each shadowed light every pixel sees from the shadow atlas and the contact
  /// shadows, and returns its target.
  fn add_visibility_pass<'a>(
    graph: &mut FrameGraph<'a>,
    ViewRecord { passes, view, .. }: ViewRecord<'a>,
    parameters: LightsParameters<'a>,
    tiles: LightTileList,
    shadowing: LightShadowingParameters<'a>,
    contact: LightContact,
  ) -> GraphTexture {
    graph
      .add_compute_pass("light visibility")
      .parameters(&parameters)
      .parameters(&shadowing)
      .parameters(&tiles.to_read())
      .buffer(tiles.args, GraphBufferAccess::Indirect)
      .record(move |context| {
        passes
          .lighting
          .lights
          .record_visibility(context, view, &parameters, &shadowing, tiles, contact);
      });

    shadowing.light_visibility_out
  }

  /// Creates the visibility target of a `width` by `height` frame.
  fn create_visibility(graph: &mut FrameGraph<'_>, (width, height): (u32, u32)) -> GraphTexture {
    graph.create_texture(
      GraphTextureDescriptor::new_2d("light visibility", width, height, LightsPass::VISIBILITY_FORMAT)
        .with_array_layer_count(LightsPass::VISIBILITY_LAYERS),
    )
  }

  /// Returns whether a light in view this frame casts a shadow.
  fn is_any_shadowed(&self) -> bool {
    self
      .records
      .iter()
      .take(self.count as usize)
      .any(|record| record.shadow.z > 0.0)
  }

  /// Adds the readback of the binning's overflow, an effect the graph cannot see.
  pub(crate) fn add_overflow_pass<'a>(&'a self, graph: &mut FrameGraph<'a>, buffers: LightBuffers) {
    graph
      .add_encoder_pass("light overflow")
      .buffer(buffers.counts, GraphBufferAccess::CopySource)
      .keep()
      .record(move |context| self.record_overflow(context.get_encoder()));
  }
}
