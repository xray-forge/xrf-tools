use xrf_streaming::StreamingPriority;

/// A band of the preload range (`GameLevelStreamingPolicy`): the share of the range it reaches to, and the priority
/// the loads of a level whose changer lies within it take.
pub(crate) struct GameLevelStreamingBand {
  pub(crate) share: f32,
  pub(crate) priority: StreamingPriority,
}
