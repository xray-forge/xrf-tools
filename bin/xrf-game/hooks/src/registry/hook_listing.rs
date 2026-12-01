use crate::registry::hook_kind::HookKind;

/// One hook point as the registry lists it for a reader: its name, what it is for, and whether it still holds the
/// default its system registered it with. Plain data, nothing of the function it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HookListing {
  pub name: String,
  pub kind: HookKind,
  /// False once anything replaced its entry, even with a function wrapping the default.
  pub is_default: bool,
}
