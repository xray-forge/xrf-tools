use crate::feature::lighting::shadows::atlas::light_shadow_set::LightShadowSet;
use crate::feature::scene::drawable::drawable_kinds::DrawableKinds;

/// A light's share of the atlas: the faces it lights with, and those being drawn at another size to replace them.
#[derive(Clone, Debug, Default)]
pub(crate) struct LightShadowEntry {
  pub shown: Option<LightShadowSet>,
  pub next: Option<LightShadowSet>,
  /// Last frame the light was in view of any view; the oldest is evicted first.
  pub seen: u64,
  /// Last frame a view asked for its faces in view; a farther view's ask that frame does not shrink them.
  pub asked: u64,
  /// Last frame the light was kept ready out of view, near the camera.
  pub warmed: u64,
  /// Scene contents when the swaying places in its range were last searched for; `None` before the first search.
  pub swaying_contents: Option<usize>,
  /// Largest lean of any swaying place in its range, per metre from the light; zero without any.
  pub swaying: f32,
  /// Drawable kinds the light casts this frame, the largest lean of their casters in metres, and the share of the light
  /// they take.
  pub casting: DrawableKinds,
  pub casting_lean: f32,
  pub casting_strength: f32,
}
