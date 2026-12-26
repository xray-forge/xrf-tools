use xrf_renderer_contract::RENDER_MAX_SHADOW_CASCADES;
use xrf_renderer_core::{
  FrameGraph, GraphBuffer, GraphBufferAccess, GraphDepthAttachment, RasterContext, RasterPassBuilder,
};

use crate::feature::lighting::shadows::cascade_target::CascadeTarget;
use crate::feature::scene::drawable::casters::dynamic_casters::DynamicCasters;
use crate::feature::scene::drawable::casters::light_casters::LightCasters;
use crate::feature::scene::drawable::casters::shadow_caster_culling::ShadowCasterCulling;
use crate::feature::scene::drawable::casters::shadow_caster_opacity::ShadowCasterOpacity;
use crate::feature::scene::drawable::drawable_kind::DrawableKind;
use crate::feature::scene::grass::cards::grass_card_shadow_parameters::GrassCardShadowParameters;
use crate::feature::scene::grass::grass_pass::GrassPass;
use crate::pass::view::view_binding::ViewBinding;

/// Timing names of the cards' draw per sun cascade.
static SUN_PASSES: [&str; RENDER_MAX_SHADOW_CASCADES] = [
  "sun shadow grass 0",
  "sun shadow grass 1",
  "sun shadow grass 2",
  "sun shadow grass 3",
];

/// Grass cards a frame draws into its near sun cascades: the pass, its bindings, the textures that cut them out, and
/// their indirect draw in the graph.
#[derive(Clone, Copy)]
pub(crate) struct GrassShadowCasters<'a> {
  pub pass: &'a GrassPass,
  pub parameters: GrassCardShadowParameters,
  pub textures: &'a wgpu::BindGroup,
  pub draw: GraphBuffer,
}

impl<'a> GrassShadowCasters<'a> {
  /// Greatest height of the grass over the ground, in metres.
  const STANDING: f32 = 3.0;
  /// Estimated cost of one cascade's draw in milliseconds, until the timer measures one.
  const SUN_SEED: f32 = 0.03;
  /// Distance from the eye in metres within which a light casts the grass's shadow, the default of Screen Space
  /// Shaders' grass shadows for non-directional lights. Each face redraws the cards as often as the trees sway, so only
  /// a few near lights should.
  const LIGHT_DISTANCE: f32 = 30.0;
  /// Lean of a tuft's tip in metres per unit of the wind's amplitude, by which a face over the cards is redrawn.
  const LEAN: f32 = 0.3;

  /// Returns the cards as the sun cascades' casters, out to `reach` metres from the eye and blocking `strength` of the
  /// sun.
  pub(crate) fn get_sun_casters(reach: f32, strength: f32) -> DynamicCasters {
    DynamicCasters {
      kind: DrawableKind::Grass,
      opacity: ShadowCasterOpacity::Translucent { strength },
      culling: ShadowCasterCulling::Reach,
      reach,
      standing: Self::STANDING,
      passes: &SUN_PASSES,
      seed: Self::SUN_SEED,
    }
  }

  /// Returns the cards as the local lights' casters, out to `reach` metres from the eye and blocking `strength` of the
  /// light.
  pub(crate) fn get_light_casters(reach: f32, strength: f32) -> LightCasters {
    LightCasters {
      kind: DrawableKind::Grass,
      reach,
      light_distance: Self::LIGHT_DISTANCE,
      lean: Self::LEAN,
      strength,
    }
  }

  /// Declares on `builder` what the cards' draw reads.
  pub(crate) fn declare<'g>(&self, builder: RasterPassBuilder<'g, 'a>) -> RasterPassBuilder<'g, 'a> {
    builder
      .buffer(self.draw, GraphBufferAccess::Indirect)
      .parameters(&self.parameters)
  }

  /// Draws the cards seen by `view` into the map of `context`'s pass, within the region already set.
  pub(crate) fn record(&self, context: &mut RasterContext<'_>, view: &ViewBinding) {
    let draw: &wgpu::Buffer = context.get_buffer(self.draw);

    self
      .pass
      .record_card_shadow(context, view, &self.parameters, self.textures, draw);
  }

  /// Declares the cards' draw into a cascade's layer of the sun's maps (`target`).
  pub(crate) fn add_pass(
    &self,
    graph: &mut FrameGraph<'a>,
    CascadeTarget {
      name,
      maps,
      layer,
      load,
      view,
    }: CascadeTarget<'a>,
  ) {
    let casters: GrassShadowCasters<'a> = *self;

    casters
      .declare(
        graph
          .add_raster_pass(name)
          .depth(GraphDepthAttachment::new(maps, load).with_array_layer(layer)),
      )
      .record(move |context| casters.record(context, view));
  }
}
