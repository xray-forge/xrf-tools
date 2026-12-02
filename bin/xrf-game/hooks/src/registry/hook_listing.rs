use crate::registry::hook_kind::HookKind;

/// Hook point listing: name, kind, and whether it holds its default. Plain data without the function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HookListing {
  pub name: String,
  pub kind: HookKind,
  /// False once replaced, even by a wrapper of the default.
  pub is_default: bool,
}
