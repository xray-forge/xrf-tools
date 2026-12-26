/// Range of atlas sizes, width and height; an atlas starts at the smallest and doubles its narrower side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LevelBuildAtlasSizes {
  pub(crate) smallest: (u32, u32),
  pub(crate) largest: (u32, u32),
}
