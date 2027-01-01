/// A crate that is a part of another one, with the crates that may use it.
pub(super) struct CratePart {
  pub(super) name: &'static str,
  pub(super) users: &'static [&'static str],
}
