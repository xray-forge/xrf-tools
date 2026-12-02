use serde::{Deserialize, Serialize};

/// How many ray model faces are of each [`ShadowCasting`](crate::shadow::shadow_casting::ShadowCasting).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShadowCastingCounts {
  pub non_casting: usize,
  pub alpha_tested: usize,
  pub opaque: usize,
}
