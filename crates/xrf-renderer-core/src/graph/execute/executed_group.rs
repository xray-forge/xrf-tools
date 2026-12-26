use std::time::Duration;

/// CPU cost of one encode group: recording its passes, and wgpu's encoding in `finish`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExecutedGroup {
  pub name: &'static str,
  pub record: Duration,
  pub finish: Duration,
}
