use xrf_renderer_contract::RENDER_MAX_SHADOW_CASCADES;

use crate::feature::scene::drawable::casters::shadow_caster_culling::ShadowCasterCulling;
use crate::feature::scene::drawable::casters::shadow_caster_opacity::ShadowCasterOpacity;
use crate::feature::scene::drawable::drawable_kind::DrawableKind;

/// Moving shadow casters of a drawable kind, drawn into every near sun cascade they land in, while still and swaying
/// geometry waits for its own redraws.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DynamicCasters {
  pub kind: DrawableKind,
  /// Share of the sun they block, which decides where in a cascade they are drawn and how often.
  pub opacity: ShadowCasterOpacity,
  /// Test that finds the cascades they land in.
  pub culling: ShadowCasterCulling,
  /// Farthest they stand from the eye, in metres.
  pub reach: f32,
  /// Greatest height over the ground in metres, by which their shadow is searched past `reach`.
  pub standing: f32,
  /// Timing names of the pass drawing them into each cascade.
  pub passes: &'static [&'static str; RENDER_MAX_SHADOW_CASCADES],
  /// Estimated cost of one cascade's draw in milliseconds, until the timer measures one.
  pub seed: f32,
}
