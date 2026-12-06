use std::any::Any;
use std::sync::Arc;

use crate::registry::hook_kind::HookKind;

/// Hook point entry: its kind, current function (an `Arc<H>` behind `Any`, so one registry holds every type), and
/// whether it is still the default.
#[derive(Clone)]
pub(crate) struct HookEntry {
  pub(crate) kind: HookKind,
  pub(crate) function: Arc<dyn Any + Send + Sync>,
  /// Set on the first replacement and never cleared, even when the replacement wraps the default.
  pub(crate) is_replaced: bool,
}
