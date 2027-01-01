/// Name of a definition that no other has.
pub(crate) struct UniqueName;

impl UniqueName {
  /// Returns `base`, with a number after it when it alone is not free.
  pub(crate) fn find(base: &str, is_free: impl Fn(&str) -> bool) -> String {
    let mut name: String = String::from(base);
    let mut number: usize = 1;

    while !is_free(&name) {
      number += 1;
      name = format!("{base}_{number}");
    }

    name
  }
}
