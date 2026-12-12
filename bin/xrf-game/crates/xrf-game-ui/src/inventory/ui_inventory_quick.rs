/// A quick slot the window shows, numbered from 1: what it names with how many of it are held, or `None` when empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiInventoryQuick {
  pub slot: u8,
  pub text: Option<String>,
}
