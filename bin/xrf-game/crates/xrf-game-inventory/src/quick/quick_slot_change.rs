/// New content of quick slot `slot`, numbered from 1. `None` as `section` empties it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuickSlotChange {
  pub slot: u8,
  pub section: Option<String>,
}
