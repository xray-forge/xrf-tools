/// One bit of a format's flag word and the name shown for it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NamedFlag {
  pub mask: u32,
  pub name: &'static str,
}

impl NamedFlag {
  pub const fn new(mask: u32, name: &'static str) -> Self {
    Self { mask, name }
  }

  /// Returns whether `flags` sets the bit.
  pub const fn is_set_in(self, flags: u32) -> bool {
    flags & self.mask != 0
  }

  /// Returns the names of the bits of `table` that `flags` sets, in table order; a set bit missing from the table is
  /// left out.
  pub fn list_set_names(table: &[Self], flags: u32) -> Vec<&'static str> {
    table
      .iter()
      .filter(|flag| flag.is_set_in(flags))
      .map(|flag| flag.name)
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use super::NamedFlag;

  #[test]
  fn lists_the_set_bits_in_the_order_of_the_table_and_leaves_out_unnamed_ones() {
    let table: [NamedFlag; 3] = [
      NamedFlag::new(1 << 0, "first"),
      NamedFlag::new(1 << 31, "last"),
      NamedFlag::new(1 << 4, "middle"),
    ];

    assert_eq!(
      NamedFlag::list_set_names(&table, (1 << 4) | (1 << 31) | (1 << 7)),
      ["last", "middle"]
    );
    assert!(NamedFlag::list_set_names(&table, 1 << 7).is_empty());
  }
}
