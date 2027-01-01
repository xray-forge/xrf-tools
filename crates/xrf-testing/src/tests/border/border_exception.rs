/// Crates that one of ours may still use against the border's rule.
pub(super) struct BorderException {
  pub(super) name: &'static str,
  pub(super) uses: &'static [&'static str],
}
