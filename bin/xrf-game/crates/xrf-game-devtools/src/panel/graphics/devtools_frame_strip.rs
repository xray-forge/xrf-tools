/// Graphics panel frame strip data: milliseconds between presented frames, oldest first, their median and p99, and the
/// summary `timings frame` prints.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DevtoolsFrameStrip {
  pub times: Vec<f32>,
  pub median: f32,
  pub p99: f32,
  pub summary: String,
}
