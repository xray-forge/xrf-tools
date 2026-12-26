use xrf_item::Item;

/// Choice of the item whose picture a slot shows.
#[derive(Clone, Debug)]
pub enum SlotChoice<'a> {
  Item {
    item: &'a Item,
    /// Other items in the slot whose own pictures show something else.
    unlike: Vec<&'a Item>,
    /// Whether a person picked it, rather than the majority of the slot's items.
    is_picked: bool,
  },
  /// No item: no picture is shared by more than half of them.
  Disputed,
  /// No item: none has a picture besides the sheet's.
  Unpictured,
}
