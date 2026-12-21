use xrf_renderer_contract::RENDER_MAX_SHADOW_CASCADES;

use crate::feature::scene::drawable::casters::shadow_caster_culling::ShadowCasterCulling;
use crate::feature::scene::drawable::casters::shadow_caster_opacity::ShadowCasterOpacity;
use crate::feature::scene::drawable::drawable_kind::DrawableKind;

/// A drawable kind's moving shadow casters, as the sun's cascades draw them: into every near cascade they land in,
/// while what stands still and sways waits its own redraws.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DynamicCasters {
  pub kind: DrawableKind,
  /// How much of the sun they take, which says what of a cascade they are drawn into and how often.
  pub opacity: ShadowCasterOpacity,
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
