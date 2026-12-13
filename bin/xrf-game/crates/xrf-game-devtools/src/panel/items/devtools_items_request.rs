/// Items panel request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DevtoolsItemsRequest {
  /// Give `count` of the item at this index of `DevtoolsItems::items` to the player.
  Give { item: usize, count: u32 },
}
