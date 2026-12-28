use std::time::Duration;

/// Time taken by [`ObjectVerifier`](crate::ObjectVerifier) for each area, the compile left out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ObjectVerificationDurations {
  pub model: Duration,
  pub skeleton: Duration,
  pub motions: Duration,
  pub geometry: Duration,
}
