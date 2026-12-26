use crate::mount::XrayMount;

/// Source a search reaches, with the search path that reaches it.
#[derive(Clone, Copy, Debug)]
pub struct XraySearchedSource<'a> {
  /// Label of the search path that reaches this source.
  pub search_path: &'a str,
  /// Mounted source.
  pub mount: &'a XrayMount,
}
