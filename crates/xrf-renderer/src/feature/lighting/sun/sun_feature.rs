use xrf_renderer_core::{GraphColorAttachment, GraphDeclaration, GraphTexture, GraphTextureDescriptor};

use crate::feature::lighting::contact_shadows::contact_shadows_recorded::ContactShadowsRecorded;
use crate::feature::lighting::sun::sun_draw::SunDraw;
use crate::feature::lighting::sun::sun_parameters::SunParameters;
use crate::feature::lighting::sun::sun_pass::SunPass;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::weather::wet::wet_targets::WetTargets;
use crate::scene::level::view::record::view_record::ViewRecord;

/// The sun drawn into the light target over the G-buffer: shadowed by its cascades, or by its trace where that sees it,
/// and by the contact shadows; how much of it each pixel sees, which combine's glint reads; and at the anchored levels
/// its coloured specular into the specular target.
#[derive(Default)]
pub(crate) struct SunFeature;

impl SunFeature {
  /// Draws the sun shadowed by the `contact` shadows and its trace (`sun_traced`), or its cascades filtered
  /// `filter_reach` texels each way where none is traced; answers how much of the sun each pixel sees.
  ///
  /// At the anchored levels it lights the water film the wetting gives the surface.
  pub(crate) fn add_passes<'a>(
    &self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    ViewRecord {
      passes,
      view,
      handles: targets,
      lit,
      ..
    }: ViewRecord<'a>,
    wet: WetTargets,
    contact: ContactShadowsRecorded,
    sun_traced: Option<GraphTexture>,
    filter_reach: u32,
  ) -> GraphTexture {
    let is_traced: bool = sun_traced.is_some();
    let sun: SunParameters<'_> = SunParameters {
      albedo_target: targets.albedo,
      normal_target: targets.normal,
      material_target: targets.material,
      depth_target: targets.depth,
      material_lut: lit.material_lut,
      brdf_table: lit.brdf_table,
      lut_sampler: lit.lut_sampler,
      lighting: lit.lighting,
      shadow_maps: lit.sun_maps.get_near(),
      far_shadow_maps: lit.sun_maps.get_far(),
      frame_shadow_maps: lit.sun_maps.get_frame(),
      shadows: lit.shadows,
      contact_shadows: contact.sun,
      contact: contact.uniform,
      sun_traced: sun_traced
        .unwrap_or_else(|| bindings.import_view(&mut *graph, "sun untraced", passes.lighting.sun.get_untraced())),
      wet_surface: wet.surface,
      wet_reach: wet.reach,
      shadow_compare: lit.shadow_compare,
    };
    let (width, height) = targets.size;
    let seen: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "sun seen",
      width,
      height,
      SunPass::SEEN_FORMAT,
    ));

    let is_split: bool = targets.specular.is_some();
    let mut pass = graph
      .add_raster_pass("sun")
      .parameters(&sun)
      .color(GraphColorAttachment::new(
        targets.light,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ))
      .color(GraphColorAttachment::new(
        seen,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ));

    if let Some(specular) = targets.specular {
      pass = pass.color(GraphColorAttachment::new(
        specular,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ));
    }

    let draw: SunDraw = SunDraw {
      is_traced,
      is_split,
      filter_reach,
    };

    pass.record(move |context| passes.lighting.sun.record(context, view, &sun, draw));

    seen
  }
}

impl ViewFeature for SunFeature {
  fn release(&mut self) {}
}
