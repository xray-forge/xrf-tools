use xrf_renderer_core::{GraphColorAttachment, GraphDeclaration, GraphTexture, GraphTextureDescriptor};

use crate::feature::image::resolve::resolve_decisions::ResolveDecisions;
use crate::feature::lighting::contact_shadows::contact_shadows_recorded::ContactShadowsRecorded;
use crate::feature::lighting::sun::sun_draw::SunDraw;
use crate::feature::lighting::sun::sun_parameters::SunParameters;
use crate::feature::lighting::sun::sun_pass::SunPass;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::weather::wet::wet_targets::WetTargets;

/// The sun drawn into the light target, shadowed by its cascades or its trace and by the contact shadows.
///
/// It also writes the share of the sun each pixel sees, which combine's glint reads, and under the shared BRDF its
/// coloured specular.
#[derive(Default)]
pub(crate) struct SunFeature {
  /// Whether a pixel where two cascades meet reads one of them, picked by dither, in place of a blend of both.
  is_dithered: bool,
}

impl SunFeature {
  /// Prepares this frame's sun: its cascades are dithered into each other where a temporal resolve averages the dither
  /// away, and blended otherwise.
  pub(crate) fn prepare(&mut self, resolve: ResolveDecisions) {
    self.is_dithered = resolve.is_temporal;
  }

  /// Draws the sun and returns the share of it each pixel sees.
  ///
  /// Its trace (`sun_traced`) shadows it, or else its cascades filtered `filter_reach` texels each way. Under the
  /// shared BRDF it lights the water film the wetting gives the surface.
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
      sun_maps: lit.sun_maps,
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
      is_dithered: self.is_dithered,
      filter_reach,
    };

    pass.record(move |context| passes.lighting.sun.record(context, view, &sun, draw));

    seen
  }
}

impl ViewFeature for SunFeature {}
