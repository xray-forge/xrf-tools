use std::sync::Arc;

use xrf_collections::HashSet;

/// Shares one allocation per distinct text while one root resolves.
///
/// Inheritance already shares the fields it copies; this shares a key name written in two sections or two files. A
/// vanilla tree resolves to 293,441 fields with 10,583 distinct key names.
#[derive(Debug, Default)]
pub struct LtxTextInterner {
  held: HashSet<Arc<str>>,
}

impl LtxTextInterner {
  /// Returns the shared handle for `text`, allocating only the first time it is seen.
  pub fn intern(&mut self, text: &str) -> Arc<str> {
    if let Some(held) = self.held.get(text) {
      return Arc::clone(held);
    }

    let shared: Arc<str> = Arc::from(text);

    self.held.insert(Arc::clone(&shared));

    shared
  }
}

#[cfg(test)]
mod test {
  use std::sync::Arc;

  use crate::dialect::LtxTextInterner;

  #[test]
  fn answers_one_allocation_for_repeated_text() {
    let mut interner: LtxTextInterner = LtxTextInterner::default();

    let first: Arc<str> = interner.intern("cost");
    let second: Arc<str> = interner.intern("cost");

    assert_eq!(&*first, "cost");
    assert!(Arc::ptr_eq(&first, &second), "repeated text to share one allocation");
  }

  #[test]
  fn keeps_distinct_text_apart() {
    let mut interner: LtxTextInterner = LtxTextInterner::default();

    let cost: Arc<str> = interner.intern("cost");
    let rpm: Arc<str> = interner.intern("rpm");

    assert!(!Arc::ptr_eq(&cost, &rpm));
    assert_eq!(&*rpm, "rpm");
  }

  #[test]
  fn a_handle_outlives_the_interner_that_made_it() {
    let held: Arc<str> = {
      let mut interner: LtxTextInterner = LtxTextInterner::default();

      interner.intern("ammo_class")
    };

    assert_eq!(&*held, "ammo_class");
  }
}
