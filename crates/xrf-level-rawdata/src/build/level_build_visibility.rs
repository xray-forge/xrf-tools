/// Position of a sphere against a sector's volume (`EVisible` of `CSector::Intersect`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LevelBuildVisibility {
  None,
  PartialOutside,
  PartialInside,
  Fully,
}
