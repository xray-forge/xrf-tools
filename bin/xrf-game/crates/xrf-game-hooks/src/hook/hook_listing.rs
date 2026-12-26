use crate::hook::hook_kind::HookKind;

/// Plain description of a hook, without its function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HookListing {
  pub name: String,
  pub kind: HookKind,
  /// Whether the hook was never replaced; a wrapper of the default counts as a replacement.
  pub is_default: bool,
}
