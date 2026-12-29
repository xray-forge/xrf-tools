/// Quick slot in the inventory window, numbered from 1.
///
/// Its text gives the item's entity and the number held; `None` when the slot is empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiInventoryQuick {
  pub slot: u8,
  pub text: Option<String>,
}
