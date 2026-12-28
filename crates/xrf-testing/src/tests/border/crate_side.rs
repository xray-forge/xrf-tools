/// Which side of the border a workspace crate is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CrateSide {
  /// `xray-*`: reads, writes or builds X-Ray's own files, and makes sense without XRF.
  XRay,
  /// Used by both sides, and knows neither.
  Shared,
  /// Helps the tests and benches of every side.
  TestSupport,
  /// Every other `xrf-*` crate.
  Ours,
}
