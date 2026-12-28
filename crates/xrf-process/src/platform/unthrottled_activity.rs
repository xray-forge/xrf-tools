/// Activity on systems that do not throttle a process for its covered windows; it holds nothing.
pub(crate) struct PlatformActivity;

impl PlatformActivity {
  pub(crate) fn begin(_reason: &str) -> Self {
    Self
  }
}
