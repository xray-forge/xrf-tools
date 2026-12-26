use xrf_streaming::StreamingPriority;

/// Band of the preload range (`GameLevelStreamingPolicy`): its outer edge as a share of the range, and the streaming
/// priority within it.
pub(crate) struct GameLevelStreamingBand {
  pub(crate) share: f32,
  pub(crate) priority: StreamingPriority,
}
