/// X-Ray crates that one of ours uses, though it is neither an importer nor a tool.
pub(super) struct BorderException {
  pub(super) name: &'static str,
  pub(super) uses: &'static [&'static str],
}
