use xrf_item::Item;

/// Which of the items in a slot it shows the picture of.
#[derive(Clone, Debug)]
pub enum SlotChoice<'a> {
  Item {
    item: &'a Item,
    /// The others in the slot whose own pictures are of something else.
    unlike: Vec<&'a Item>,
    /// Whether a person picked it, rather than most of the slot's items sharing its picture.
    is_picked: bool,
  },
  /// None, as its items' pictures are of different things and no one of them is of most.
  Disputed,
  /// None, as none has a picture besides the sheet's.
  Unpictured,
}
