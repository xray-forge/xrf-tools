/// What the graphics panel's strip draws: the milliseconds between each two presented frames over its span, oldest first, their
/// median and p99, and the summary line the console's `frame_times` says for them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeveloperFrameStrip {
  pub times: Vec<f32>,
  pub median: f32,
  pub p99: f32,
  pub summary: String,
}
