use crate::contract::feature::lighting::render_shadow_settings::RENDER_MAX_SHADOW_CASCADES;
use crate::feature::scene::drawable::casters::shadow_caster_culling::ShadowCasterCulling;
use crate::feature::scene::drawable::casters::shadow_update_mode::ShadowUpdateMode;
use crate::feature::scene::drawable::drawable_kind::DrawableKind;

/// A drawable kind's moving shadow casters, as the sun's cascades draw them: over the kept layer of every near cascade
/// they land in, again whenever they change, while what stands still and sways waits its own redraws.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DynamicCasters {
  pub kind: DrawableKind,
  /// How often they change, which a cascade they land in is drawn again by.
  pub update: ShadowUpdateMode,
  /// How the cascades they land in are found.
  pub culling: ShadowCasterCulling,
  /// Metres from the eye they stand within, which the nearest cascades covering it are drawn with them.
  pub reach: f32,
  /// Metres they stand at most over the ground, which where they land is sampled past their reach for.
  pub standing: f32,
  /// The pass drawing them into each cascade, as the frame's timings name it.
  pub passes: &'static [&'static str; RENDER_MAX_SHADOW_CASCADES],
  /// Milliseconds a cascade's draw of them costs before the timer measured one.
  pub seed: f32,
}
