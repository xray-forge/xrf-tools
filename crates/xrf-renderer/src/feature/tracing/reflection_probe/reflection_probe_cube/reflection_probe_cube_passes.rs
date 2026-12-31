use xrf_math::glam::{UVec4, Vec4};
use xrf_renderer_contract::VertexLayout;
use xrf_renderer_core::{
  GraphBuffer, GraphBufferAccess, GraphColorAttachment, GraphDeclaration, GraphDepthAttachment, GraphTexture,
  GraphTextureDescriptor, StorageValue, UniformBinding,
};

use crate::feature::lighting::shadows::static_shadow_pass::StaticShadowPass;
use crate::feature::scene::statics::draw::static_draw_bindings::StaticDrawBindings;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::feature::scene::statics::gbuffer::static_gbuffer_draw::StaticGBufferDraw;
use crate::feature::scene::statics::gbuffer::static_gbuffer_part::StaticGBufferPart;
use crate::feature::scene::statics::static_scene_handles::StaticSceneHandles;
use crate::feature::tracing::reflection_probe::reflection_probe_band::ReflectionProbeBand;
use crate::feature::tracing::reflection_probe::reflection_probe_cube::{
  BAND_PASSES, DRAW_PASSES, FaceDue, ReflectionProbeCube,
};
use crate::feature::tracing::reflection_probe::reflection_probe_faces::ReflectionProbeFaces;
use crate::feature::tracing::reflection_probe::reflection_probe_parameters::ReflectionProbeParameters;
use crate::feature::tracing::reflection_probe::reflection_probe_pass::ReflectionProbePass;
use crate::feature::tracing::reflection_probe::reflection_probe_uniform::ReflectionProbeUniform;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::indirect_args::IndirectArgs;
use crate::pass::view::view_binding::ViewBinding;

impl ReflectionProbeCube {
  /// Declares this frame's band of the redrawn face, into the spare G-buffer; then, for each face it lights, its draw
  /// when it is drawn whole, and the resolve of its band into `faces`, the prefiltered cube's first mip.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    sky: &SkyParameters<'a>,
    faces: GraphTexture,
  ) {
    let Some(kept) = &self.faces else {
      return;
    };
    if self.band_due.is_none() && self.due.is_empty() {
      return;
    }

    let targets: [GraphTexture; 4] = std::array::from_fn(|target| {
      bindings.import_view(
        &mut *graph,
        ReflectionProbeFaces::FORMATS[target].0,
        &kept.get_arrays()[target],
      )
    });

    if let (Some(band), Some(redraw), Some(slot)) = (self.band_due, self.redraw, self.band_slot) {
      self.add_draw_passes(
        GraphDeclaration::new(graph, bindings, runtime),
        record,
        (&self.band_view, slot),
        BAND_PASSES[redraw.face as usize][0],
        (Some(band), kept.get_spare_layer()),
        targets,
      );
    }

    for due in &self.due {
      if let Some(slot) = due.slot {
        self.add_draw_passes(
          GraphDeclaration::new(graph, bindings, runtime),
          record,
          (&self.face_views[due.face as usize], slot),
          DRAW_PASSES[0],
          (None, kept.get_face_layer(due.face)),
          targets,
        );
      }

      self.add_resolve_pass(
        GraphDeclaration::new(graph, bindings, runtime),
        record,
        sky,
        *due,
        (targets, faces),
      );
    }
  }

  /// Declares the resolve of the band `due` of a face, from the G-buffer `targets` into `faces`.
  fn add_resolve_pass<'a>(
    &'a self,
    GraphDeclaration { graph, runtime, .. }: GraphDeclaration<'_, 'a>,
    ViewRecord { passes, lit, .. }: ViewRecord<'a>,
    sky: &SkyParameters<'a>,
    FaceDue { face, band, .. }: FaceDue,
    (targets, faces): ([GraphTexture; 4], GraphTexture),
  ) {
    let size: u32 = self.size;
    let Some(kept) = &self.faces else {
      return;
    };
    let view: &ViewBinding = &self.face_views[face as usize];
    let [albedo, normal, material, depth]: [GraphTexture; 4] = targets;
    let region: [u32; 4] = band.get_region(size);
    let settings: UniformBinding<ReflectionProbeUniform> = runtime.push_uniform(&ReflectionProbeUniform {
      to_sun: self.to_sun.extend(0.0),
      face: Vec4::new(
        face as f32,
        size as f32,
        kept.drawn as f32,
        kept.get_face_layer(face) as f32,
      ),
      region: UVec4::from(region),
    });
    let parameters: ReflectionProbeParameters<'_> = ReflectionProbeParameters {
      depth_target: depth,
      albedo_target: albedo,
      normal_target: normal,
      material_target: material,
      material_lut: lit.material_lut,
      lut_sampler: lit.lut_sampler,
      sky_cube_0: sky.sky_cube_0,
      sky_cube_1: sky.sky_cube_1,
      sky_environment_0: sky.sky_environment_0,
      sky_environment_1: sky.sky_environment_1,
      sky_clouds_0: sky.sky_clouds_0,
      sky_clouds_1: sky.sky_clouds_1,
      sky_clamp: sky.sky_clamp,
      sky_repeat: sky.sky_repeat,
      lighting: lit.lighting,
      exposure: StorageValue::new(lit.exposure),
      settings,
      faces,
    };

    graph
      .add_compute_pass(ReflectionProbePass::RESOLVE_PASS)
      .parameters(&parameters)
      .record(move |context| {
        passes
          .tracing
          .reflection_probe
          .record(context, view, region, &parameters);
      });
  }

  /// Declares a draw by `view` into `layer` of the G-buffer `targets`, from its `slot` of the view's shadow culls: the
  /// whole face, or a `band` of it. The first band clears the layer.
  fn add_draw_passes<'a>(
    &'a self,
    GraphDeclaration { graph, .. }: GraphDeclaration<'_, 'a>,
    ViewRecord {
      passes,
      textures,
      statics,
      shadow_culls: culled,
      ..
    }: ViewRecord<'a>,
    (view, slot): (&'a ViewBinding, u32),
    draw_pass: &'static str,
    (band, layer): (Option<ReflectionProbeBand>, u32),
    [albedo, normal, material, depth]: [GraphTexture; 4],
  ) {
    let scene: &StaticSceneHandles = &statics;
    // Culled like a shadow: tree rows as meshes at any level of detail, no water, and no early occlusion. todo: draw
    // the movable objects into the faces, which the shadow's cull leaves out since a face is kept until what it holds
    // changes; an untraced reflection off the screen misses them until then.
    let args: GraphBuffer = culled.args;
    let offset: u64 = culled.get_args_offset(slot);
    let layouts: [StaticDrawParameters; VertexLayout::COUNT] = culled.get_layout_draws(scene, slot);
    let draws: StaticDraws = StaticDraws {
      layouts,
      impostors: scene.get_camera_draws().impostors,
    };
    let drawn: u32 = self.faces.as_ref().map_or(0, |faces| faces.drawn);
    let region: [u32; 4] = band.map_or([0, 0, drawn, drawn], |band| band.get_region(drawn));
    let (color_load, depth_load): (wgpu::LoadOp<wgpu::Color>, wgpu::LoadOp<f32>) = match band {
      Some(band) if band.first > 0 => (wgpu::LoadOp::Load, wgpu::LoadOp::Load),
      _ => (wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), wgpu::LoadOp::Clear(0.0)),
    };
    // The G-buffer pass also writes motion and relief targets, which nothing reads for a face.
    let motion: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "reflection_probe motion",
      drawn,
      drawn,
      ViewTargets::MOTION,
    ));
    let relief: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "reflection_probe relief",
      drawn,
      drawn,
      ViewTargets::RELIEF,
    ));

    let builder = [albedo, normal, material]
      .into_iter()
      .fold(graph.add_raster_pass(draw_pass), |builder, texture| {
        builder.color(GraphColorAttachment::new(texture, color_load).with_array_layer(layer))
      })
      .color(GraphColorAttachment::new(
        motion,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ))
      .color(GraphColorAttachment::new(
        relief,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ))
      .depth(GraphDepthAttachment::new(depth, depth_load).with_array_layer(layer))
      .buffer(args, GraphBufferAccess::Indirect);

    StaticDraws::declare_layouts(builder, &layouts).record(move |context| {
      let args: IndirectArgs<'_> = IndirectArgs {
        buffer: context.get_buffer(args),
        offset,
      };

      StaticShadowPass::set_region(context, region);

      // Depth of the cut-outs, then the shading of every surface, in one pass.
      for part in [StaticGBufferPart::Depth, StaticGBufferPart::Shading] {
        passes.scene.gbuffer.record(
          context,
          StaticDrawBindings::new(view, &draws, textures),
          args,
          StaticGBufferDraw {
            part,
            ..StaticGBufferDraw::default()
          },
        );
      }
    });
  }
}
