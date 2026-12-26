/// Quick slot with a section: its number from 1, the section, and the count the owner holds anywhere
/// (`dwfGetSameItemCount`), which may be zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameQuickModel {
  pub slot: u8,
  pub section: String,
  pub count: usize,
}
