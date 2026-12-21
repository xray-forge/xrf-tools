use xrf_renderer_contract::RENDER_MAX_SHADOW_CASCADES;
use xrf_renderer_core::{
  FrameGraph, GraphBuffer, GraphBufferAccess, GraphDepthAttachment, RasterContext, RasterPassBuilder,
};

use crate::feature::lighting::shadows::cascade_target::CascadeTarget;
use crate::feature::scene::drawable::casters::dynamic_casters::DynamicCasters;
use crate::feature::scene::drawable::casters::light_casters::LightCasters;
use crate::feature::scene::drawable::casters::shadow_caster_culling::ShadowCasterCulling;
use crate::feature::scene::drawable::casters::shadow_update_mode::ShadowUpdateMode;
use crate::feature::scene::drawable::drawable_kind::DrawableKind;
use crate::feature::scene::grass::cards::grass_card_shadow_parameters::GrassCardShadowParameters;
use crate::feature::scene::grass::grass_pass::GrassPass;
use crate::pass::view::view_binding::ViewBinding;

/// The cards' draw into each sun cascade, as the frame's timings name it.
static SUN_PASSES: [&str; RENDER_MAX_SHADOW_CASCADES] = [
  "sun shadow grass 0",
  "sun shadow grass 1",
  "sun shadow grass 2",
  "sun shadow grass 3",
];

/// The grass's cards a frame draws into its near sun cascades, where those shadow it: the pass, what their draw reads
/// and the textures it cuts them by, and their indirect draw as the graph knows it.
#[derive(Clone, Copy)]
pub(crate) struct GrassShadowCasters<'a> {
  pub pass: &'a GrassPass,
  pub parameters: GrassCardShadowParameters,
  pub textures: &'a wgpu::BindGroup,
  pub draw: GraphBuffer,
}

impl<'a> GrassShadowCasters<'a> {
  /// Metres the grass stands at most over the ground.
  const STANDING: f32 = 3.0;
  /// Metres a grass pixel is raised towards the sun at a height of one, about a tuft's, so only what stands higher
  /// than a tuft shades it. The cards cast the grass's shadow on the ground; read back on the tuft that drew them, they
  /// turned it a black body a few metres off, where a cascade's texel is wider than a blade, and a lattice across its
  /// blades nearer. Neither engine's grass casts at all.
  const RISE: f32 = 0.75;
  /// Milliseconds a cascade's draw of the cards costs before the timer measured one.
  const SUN_SEED: f32 = 0.03;
  /// Metres from the eye within which a light casts the grass's shadow, as Screen Space Shaders' grass shadows for
  /// non-directional lights default to: each of its faces draws the cards again as often as the trees' sway, so a few
  /// nearest lights pay it.
  const LIGHT_DISTANCE: f32 = 30.0;
  /// How far a tuft's tip leans for the wind's amplitude, in metres, which a face over the cards is drawn again for as a
  /// tree is.
  const LEAN: f32 = 0.3;

  /// The cards as the sun's cascades draw them every frame, standing out to `reach` metres from the eye, every tuft
  /// scaled by `height`.
  pub(crate) fn get_sun_casters(reach: f32, height: f32) -> DynamicCasters {
    DynamicCasters {
      kind: DrawableKind::Grass,
      update: ShadowUpdateMode::EveryFrame,
      culling: ShadowCasterCulling::Reach,
      reach,
      standing: Self::STANDING,
      rise: Self::RISE * height,
      passes: &SUN_PASSES,
      seed: Self::SUN_SEED,
    }
  }

  /// The cards as the local lights' faces draw them, standing out to `reach` metres from the eye.
  pub(crate) fn get_light_casters(reach: f32) -> LightCasters {
    LightCasters {
      kind: DrawableKind::Grass,
      reach,
      light_distance: Self::LIGHT_DISTANCE,
      lean: Self::LEAN,
    }
  }

  /// Declares on `builder` what the cards' draw reads: its indirect arguments, their corners, their records and the
  /// models.
  pub(crate) fn declare<'g>(&self, builder: RasterPassBuilder<'g, 'a>) -> RasterPassBuilder<'g, 'a> {
    builder
      .buffer(self.draw, GraphBufferAccess::Indirect)
      .parameters(&self.parameters)
  }

  /// Draws the cards into the map `context`'s pass draws into, seen by `view`, within the region already set.
  pub(crate) fn record(&self, context: &mut RasterContext<'_>, view: &ViewBinding) {
    let draw: &wgpu::Buffer = context.get_buffer(self.draw);

    self
      .pass
      .record_card_shadow(context, view, &self.parameters, self.textures, draw);
  }

  /// Declares the cards' draw into a cascade of the sun's maps (`target`), over what it holds.
  pub(crate) fn add_pass(
    &self,
    graph: &mut FrameGraph<'a>,
    CascadeTarget {
      name,
      maps,
      layer,
      view,
    }: CascadeTarget<'a>,
  ) {
    let casters: GrassShadowCasters<'a> = *self;

    casters
      .declare(
        graph
          .add_raster_pass(name)
          .depth(GraphDepthAttachment::new(maps, wgpu::LoadOp::Load).with_array_layer(layer)),
      )
      .record(move |context| casters.record(context, view));
  }
}
