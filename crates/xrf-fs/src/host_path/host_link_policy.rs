/// Treatment of links already present below the root of a [`crate::HostDestination`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum HostLinkPolicy {
  /// Write through links, junctions and mod-manager overlays as the filesystem resolves them.
  #[default]
  Follow,
  /// Refuse to descend through or write over any link below the root; on Windows, any reparse point.
  Refuse,
}
