/// Items panel request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DevtoolsItemsRequest {
  /// Gives the player `count` of the item at this index of `DevtoolsItems::items`.
  Give { item: usize, count: u32 },
}
