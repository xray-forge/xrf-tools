/// What a quick slot is set to: quick slot `slot`, numbered from 1, names `section`, or nothing with `None`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuickSlotChange {
  pub slot: u8,
  pub section: Option<String>,
}
