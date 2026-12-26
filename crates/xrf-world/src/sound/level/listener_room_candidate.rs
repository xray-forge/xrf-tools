use xrf_renderer_contract::RenderSceneId;

/// Scene considered for the listener's room.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ListenerRoomCandidate {
  pub scene: RenderSceneId,
  /// Whether the listening viewport shows the scene.
  pub is_listened: bool,
  /// Whether a viewport draws a sequence of the scene, and so hears it at the sequence's times.
  pub is_capturing_sequence: bool,
}
