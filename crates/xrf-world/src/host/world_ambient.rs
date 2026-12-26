use std::time::Duration;

/// Ambient that a keyframe's `ambient` names, `CEnvAmbient`: its sound channels, and its effects near the camera.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorldAmbient {
  /// Section names of the sound channels, in the ambient's order.
  pub sound_channels: Vec<String>,
  /// Section names of the effects; empty plays none.
  pub effects: Vec<String>,
  /// Shortest wait between the starts of two effects, `m_effect_period.x`.
  pub least_period: Duration,
  /// Longest wait between the starts of two effects, `m_effect_period.y`.
  pub most_period: Duration,
}
