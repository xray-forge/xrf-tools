/// GPU milliseconds of one pass, or one merged render pass, in one frame, with that frame's tag.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphTaggedTime {
  pub tag: u64,
  /// Name of the pass, or of each pass merged into the render pass.
  pub passes: Vec<&'static str>,
  pub gpu_time: f32,
}
