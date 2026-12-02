use xrf_renderer_core::{FrameGraph, GraphBufferAccess, GraphDepthAttachment};

use crate::contract::feature::lighting::render_shadow_settings::RENDER_MAX_SHADOW_CASCADES;
use crate::feature::lighting::shadows::cascade_target::CascadeTarget;
use crate::feature::lighting::shadows::shadow_casters::ShadowCasters;
use crate::feature::scene::drawable::casters::per_frame_casters::PerFrameCasters;
use crate::feature::scene::drawable::drawable_kind::DrawableKind;
use crate::feature::scene::drawable::movable::movable_cut::MovableCut;
use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
use crate::feature::scene::statics::cull::static_cull_uniform::StaticCullUniform;
use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::feature::scene::statics::draw::static_layout_bindings::StaticLayoutBindings;
use crate::pass::level_passes::LevelPasses;

/// The movable objects' draw into each sun cascade, and their cull before it, as the frame's timings name them.
static SUN_PASSES: [&str; RENDER_MAX_SHADOW_CASCADES] = [
  "sun shadow movable 0",
  "sun shadow movable 1",
  "sun shadow movable 2",
  "sun shadow movable 3",
];
static CULL_PASSES: [&str; RENDER_MAX_SHADOW_CASCADES] = [
  "sun shadow movable cull 0",
  "sun shadow movable cull 1",
  "sun shadow movable cull 2",
  "sun shadow movable cull 3",
];

/// The static scene's movable objects a frame casts into the sun's cascades they land in: each cascade's cull of the
/// movable rows alone and its draw of what that listed, over what the cascade keeps, through the static shadow's
/// pipelines.
#[derive(Clone, Copy)]
pub(crate) struct MovableShadowCasters<'a> {
  pub passes: LevelPasses<'a>,
  pub textures: &'a wgpu::BindGroup,
  /// The view's cull uniform, which every shadow's cull reads its levels of detail from.
  pub params: &'a StaticCullUniform,
  /// Each cascade's cull and draw of them, where one was readied this frame.
  pub cuts: [Option<MovableCut>; RENDER_MAX_SHADOW_CASCADES],
}

impl<'a> MovableShadowCasters<'a> {
  /// Metres a movable object's shadow is looked for past the reach of its sphere: about a creature's height.
  const STANDING: f32 = 2.0;
  /// Milliseconds a cascade's cull and draw of them costs before the timer measured one.
  const SUN_SEED: f32 = 0.05;

  /// The movable objects as the sun's cascades draw them every frame, standing out to `reach` metres from the eye.
  pub(crate) fn get_sun_casters(reach: f32) -> PerFrameCasters {
    PerFrameCasters {
      kind: DrawableKind::Movable,
      reach,
      standing: Self::STANDING,
      passes: &SUN_PASSES,
      seed: Self::SUN_SEED,
    }
  }

  /// Declares the movable rows' cull into a cascade of the sun's maps (`target`) and their draw over what it holds;
  /// nothing where no cut was readied for it.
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
    let Some(MovableCut { args, cull, layouts }) = self.cuts.get(layer as usize).copied().flatten() else {
      return;
    };
    let Self {
      passes,
      textures,
      params,
      ..
    } = *self;

    graph
      .add_compute_pass(CULL_PASSES[layer as usize])
      .parameters(&cull)
      .record(move |context| {
        passes
          .scene
          .cull
          .record_shadow(context, view, &cull, params, ShadowCull::Movable);
      });
    StaticDraws::declare_layouts(
      graph
        .add_raster_pass(name)
        .depth(GraphDepthAttachment::new(maps, wgpu::LoadOp::Load).with_array_layer(layer))
        .buffer(args, GraphBufferAccess::Indirect),
      &layouts,
    )
    .record(move |context| {
      let args: &wgpu::Buffer = context.get_buffer(args);

      passes.lighting.shadow.record_some(
        context,
        StaticLayoutBindings::new(view, &layouts, textures),
        args,
        ShadowCasters::Movable,
      );
    });
  }
}
