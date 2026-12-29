use xrf_renderer_contract::{RenderShadowSettings, RenderViewOptions};
use xrf_renderer_core::{GraphColorAttachment, GraphDeclaration, GraphTexture, GraphTextureDescriptor, UniformBinding};

use crate::feature::lighting::contact_shadows::contact_grass::ContactGrass;
use crate::feature::lighting::contact_shadows::contact_shadow_parameters::ContactShadowParameters;
use crate::feature::lighting::contact_shadows::contact_shadow_pass::ContactShadowPass;
use crate::feature::lighting::contact_shadows::contact_shadow_uniform::ContactShadowUniform;
use crate::feature::lighting::contact_shadows::contact_shadows_recorded::ContactShadowsRecorded;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;
use crate::feature::view::level_passes::LevelPasses;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::pass::view::view_binding::ViewBinding;

/// Contact shadows marched over the frame's depth while the view is lit and solid.
///
/// The sun's go into a target at the frame's size or half of it, which the sun's pass upsamples and multiplies its
/// shadow by; none are marched while the sun lights nothing. The lights march theirs in their own pass.
#[derive(Default)]
pub(crate) struct ContactShadowFeature {
  /// Whether the sun's contact shadows are marched this frame.
  is_sun: bool,
  uniform: ContactShadowUniform,
}

impl ContactShadowFeature {
  /// Prepares this frame's contact shadows for a frame drawn `height` texels tall and resolved `resolved_height` tall.
  ///
  /// `noise_frame` turns the march's noise.
  pub(crate) fn prepare(
    &mut self,
    options: &RenderViewOptions,
    lighting: &LightingUniform,
    height: u32,
    resolved_height: u32,
    noise_frame: u32,
  ) {
    let shadows: &RenderShadowSettings = &options.features.shadows;
    let is_marched: bool = options.mode.is_lit && !options.mode.is_wireframe;

    self.is_sun = is_marched && lighting.is_sunlit() && shadows.is_sun_contact_drawn();
    self.uniform = if is_marched {
      ContactShadowUniform::new(
        &shadows.contact,
        lighting.to_sun,
        height,
        noise_frame,
        ContactGrass::new(&options.features.grass),
        options.features.grass.foliage.get_shadow_strength(),
        shadows.contact.is_full_resolution || Self::is_half_scale_or_less(height, resolved_height),
      )
    } else {
      ContactShadowUniform::default()
    };
  }

  /// Returns whether a frame drawn `height` texels tall has at most half its resolved height (Performance, Ultra
  /// Performance).
  ///
  /// The sun's march then runs at the frame's full size: at half of it, grass contact shadows jump between frames.
  pub(crate) fn is_half_scale_or_less(height: u32, resolved_height: u32) -> bool {
    height * 2 <= resolved_height + 1
  }

  /// Returns the most lights each texel marches contact shadows towards this frame; zero when the lights march none.
  pub(crate) fn get_light_count(&self) -> u32 {
    self.uniform.lights
  }

  /// Adds the sun's contact shadows and returns them, or a lit texel when none are marched, with the uniform the lights
  /// march theirs by.
  pub(crate) fn add_passes<'a>(
    &self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    passes: LevelPasses<'a>,
    view: &'a ViewBinding,
    targets: ViewTargetHandles,
  ) -> ContactShadowsRecorded {
    let contact: UniformBinding<ContactShadowUniform> = runtime.push_uniform(&self.uniform);

    if !self.is_sun {
      return ContactShadowsRecorded {
        sun: bindings.import_view(graph, "contact shadows lit", passes.lighting.contact_shadows.get_lit()),
        uniform: contact,
      };
    }

    let (width, height) = targets.size;
    let stride: u32 = self.uniform.stride.max(1);
    let marched: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "contact shadows",
      width.div_ceil(stride),
      height.div_ceil(stride),
      ContactShadowPass::FORMAT,
    ));
    let parameters: ContactShadowParameters = ContactShadowParameters {
      normal_target: targets.normal,
      material_target: targets.material,
      depth_target: targets.depth,
      contact,
    };

    graph
      .add_raster_pass("contact shadows")
      .parameters(&parameters)
      .color(GraphColorAttachment::new(
        marched,
        wgpu::LoadOp::Clear(wgpu::Color::WHITE),
      ))
      .record(move |context| passes.lighting.contact_shadows.record(context, view, &parameters));

    ContactShadowsRecorded {
      sun: marched,
      uniform: contact,
    }
  }
}

impl ViewFeature for ContactShadowFeature {}
