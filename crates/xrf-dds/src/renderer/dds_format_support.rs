/// Support of a layout by a renderer.
///
/// `Unverified` means that nobody has checked the loader, which is not a refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DdsFormatSupport {
  Supported,
  Unsupported,
  Unverified,
}
