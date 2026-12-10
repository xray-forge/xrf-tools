use xrf_renderer_contract::RenderSceneId;

/// One scene the world plays, as the choice of the room heard sees it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ListenerRoomCandidate {
  pub scene: RenderSceneId,
  /// Whether the listening viewport shows it.
  pub is_listened: bool,
  /// Whether a viewport draws a sequence of it, which hears it at the sequence's times.
  pub is_capturing_sequence: bool,
}
