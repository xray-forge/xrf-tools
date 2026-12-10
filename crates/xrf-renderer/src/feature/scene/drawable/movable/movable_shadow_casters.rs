use xrf_renderer_core::{FrameGraph, GraphBufferAccess, GraphDepthAttachment};

use crate::contract::feature::lighting::render_shadow_settings::RENDER_MAX_SHADOW_CASCADES;
use crate::feature::lighting::shadows::cascade_target::CascadeTarget;
use crate::feature::lighting::shadows::shadow_casters::ShadowCasters;
use crate::feature::scene::drawable::casters::dynamic_casters::DynamicCasters;
use crate::feature::scene::drawable::casters::shadow_caster_culling::ShadowCasterCulling;
use crate::feature::scene::drawable::casters::shadow_update_mode::ShadowUpdateMode;
use crate::feature::scene::drawable::drawable_kind::DrawableKind;
use crate::feature::scene::drawable::movable::movable_cut::MovableCut;
use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::feature::scene::statics::draw::static_layout_bindings::StaticLayoutBindings;
use crate::pass::build::indirect_args::IndirectArgs;
use crate::pass::level_passes::LevelPasses;

/// Timing names of the movable objects' draw per sun cascade.
static SUN_PASSES: [&str; RENDER_MAX_SHADOW_CASCADES] = [
  "sun shadow movable 0",
  "sun shadow movable 1",
  "sun shadow movable 2",
  "sun shadow movable 3",
];

/// Movable objects cast into the sun cascades they reach: per cascade, a draw of the movable rows its slot of the
/// view's culls holds over the kept cascade, using the static shadow pipelines.
#[derive(Clone, Copy)]
pub(crate) struct MovableShadowCasters<'a> {
  pub passes: LevelPasses<'a>,
  pub textures: &'a wgpu::BindGroup,
  /// Per-cascade draw, where readied this frame.
  pub cuts: [Option<MovableCut>; RENDER_MAX_SHADOW_CASCADES],
}

impl<'a> MovableShadowCasters<'a> {
  /// Extra reach in metres past a movable object's sphere when looking for its shadow, about a creature's height.
  const STANDING: f32 = 2.0;
  /// Estimated cascade cull and draw cost in milliseconds before the timer measures one.
  const SUN_SEED: f32 = 0.05;

  /// Returns the dynamic sun casters for movable objects, landing where their bounds reach a cascade out to `reach`
  /// metres from the eye, drawn again where the scene logs a change of them.
  pub(crate) fn get_sun_casters(reach: f32) -> DynamicCasters {
    DynamicCasters {
      kind: DrawableKind::Movable,
      update: ShadowUpdateMode::OnChange,
      culling: ShadowCasterCulling::Bounds,
      reach,
      standing: Self::STANDING,
      passes: &SUN_PASSES,
      seed: Self::SUN_SEED,
    }
  }

  /// Declares the movable rows' draw over sun cascade `target`; nothing when no cut was readied.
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
    let Some(MovableCut { args, offset, layouts }) = self.cuts.get(layer as usize).copied().flatten() else {
      return;
    };
    let Self { passes, textures, .. } = *self;

    StaticDraws::declare_layouts(
      graph
        .add_raster_pass(name)
        .depth(GraphDepthAttachment::new(maps, wgpu::LoadOp::Load).with_array_layer(layer))
        .buffer(args, GraphBufferAccess::Indirect),
      &layouts,
    )
    .record(move |context| {
      let args: IndirectArgs<'_> = IndirectArgs {
        buffer: context.get_buffer(args),
        offset,
      };

      passes.lighting.shadow.record_casters(
        context,
        StaticLayoutBindings::new(view, &layouts, textures),
        args,
        ShadowCasters::Movable,
      );
    });
  }
}
