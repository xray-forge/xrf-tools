/// Slot of a store: its item's index among the dense records, or `FREE`, and the generation a valid handle carries.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ProxySlot {
  pub dense: u32,
  pub generation: u32,
}

impl ProxySlot {
  /// Index of a slot without an item.
  pub(super) const FREE: u32 = u32::MAX;
}
