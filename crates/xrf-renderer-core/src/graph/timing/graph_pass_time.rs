use serde::Serialize;

/// Mean GPU milliseconds per timed frame of one pass, or of one merged render pass.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphPassTime {
  pub name: String,
  pub gpu_time: f32,
}
