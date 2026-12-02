use crate::mount::XrayMount;

/// One source a search reaches, and the search path that reaches it.
#[derive(Clone, Copy, Debug)]
pub struct XraySearchedSource<'a> {
  /// Label of the search path that reaches this source.
  pub search_path: &'a str,
  /// The mounted source itself, which answers for what it holds and how the plan described it.
  pub mount: &'a XrayMount,
}
