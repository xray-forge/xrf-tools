/// A quick slot naming a section, as the HUD and `inventory` show it: its number from 1, the section, and how many of
/// it the owner holds anywhere (`dwfGetSameItemCount`), none once its last is used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameQuickFrame {
  pub slot: u8,
  pub section: String,
  pub count: usize,
}
