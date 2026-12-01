use std::any::Any;
use std::sync::Arc;

use crate::registry::hook_kind::HookKind;

/// A hook point's entry: what it is for, the function it holds now, an `Arc<H>` of the point's function type kept
/// behind `Any` so one registry holds every point's, and whether that is still the default it was registered with.
#[derive(Clone)]
pub(crate) struct HookEntry {
  pub(crate) kind: HookKind,
  pub(crate) function: Arc<dyn Any + Send + Sync>,
  /// Set by the first replacement and never cleared: a script wrapping the default still replaced it.
  pub(crate) is_replaced: bool,
}
