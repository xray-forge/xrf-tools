use xrf_math::glam::Vec2;
use xrf_renderer_contract::{RenderGrassSettings, RenderShadowSettings, RenderViewOptions};
use xrf_renderer_core::{GraphColorAttachment, GraphDeclaration, GraphTexture, GraphTextureDescriptor, UniformBinding};

use crate::feature::lighting::contact_shadows::contact_shadow_parameters::ContactShadowParameters;
use crate::feature::lighting::contact_shadows::contact_shadow_pass::ContactShadowPass;
use crate::feature::lighting::contact_shadows::contact_shadow_uniform::ContactShadowUniform;
use crate::feature::lighting::contact_shadows::contact_shadows_recorded::ContactShadowsRecorded;
use crate::feature::scene::grass::cards::grass_cards::GrassCards;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;
use crate::pass::level_passes::LevelPasses;
use crate::pass::view::view_binding::ViewBinding;

/// The contact shadows, marched over the frame's depth where the view is lit and solid: the sun's under its cascades,
/// at the frame's size or half of it into a target the sun brings up and multiplies its own by, none while the sun
/// lights nothing (a weather's night); and the lights', which the lights march in their own pass.
#[derive(Default)]
pub(crate) struct ContactShadowFeature {
  /// Whether the sun's are marched this frame.
  is_sun: bool,
  uniform: ContactShadowUniform,
}

impl ContactShadowFeature {
  /// Takes this frame's contact shadows towards the sun as the frame's `lighting` gives it, for a frame drawn `height`
  /// texels tall and resolved `resolved_height` tall, their noise turned by `noise_frame`.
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
        Self::get_grass_reach(options),
        shadows.contact.is_full_resolution || Self::is_half_scale_or_less(height, resolved_height),
      )
    } else {
      ContactShadowUniform::default()
    };
  }

  /// Whether a frame drawn `height` texels tall renders at half the scale of its resolved height or less (Performance,
  /// Ultra Performance), where the sun's march takes the frame's full size: at half of it a march of a sixth of the
  /// screen's texels each way set the grass's contact shadows jumping between frames, and at the full size it costs no
  /// more than half of a frame drawn whole.
  pub(crate) fn is_half_scale_or_less(height: u32, resolved_height: u32) -> bool {
    height * 2 <= resolved_height + 1
  }

  /// Metres from the eye the grass hides contact shadows' rays to, and from where it fades out: none while it casts
  /// none.
  fn get_grass_reach(options: &RenderViewOptions) -> Vec2 {
    let grass: &RenderGrassSettings = &options.features.grass;

    if !grass.is_enabled || !grass.is_shadowed {
      return Vec2::ZERO;
    }

    let (reach, fade) = GrassCards::get_reach(grass, None);

    Vec2::new(reach, reach - fade)
  }

  /// Lights each texel marches contact shadows towards at most this frame: none while the lights march none.
  pub(crate) fn get_light_count(&self) -> u32 {
    self.uniform.lights
  }

  /// Adds the sun's contact shadows, answering what the sun multiplies its own by, a lit texel where none are marched,
  /// and the uniform the lights read theirs by.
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
