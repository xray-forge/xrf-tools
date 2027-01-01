/// March of a height under a surface, which gives it depth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterialParallax {
  /// Steep parallax mapping, for a deep height made for it.
  Steep,
  /// Parallax occlusion mapping, shallower, for any height.
  Occlusion,
}
