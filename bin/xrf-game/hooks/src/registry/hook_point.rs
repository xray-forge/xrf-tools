use std::marker::PhantomData;

use crate::registry::hook_kind::HookKind;

/// Declared hook point: name, kind, and function type `H` (a `dyn Fn`), so systems read it typed and script overrides
/// are type-checked.
pub struct HookPoint<H: ?Sized> {
  pub name: &'static str,
  pub kind: HookKind,
  function: PhantomData<fn() -> Box<H>>,
}

impl<H: ?Sized> HookPoint<H> {
  pub const fn new(name: &'static str, kind: HookKind) -> Self {
    Self {
      name,
      kind,
      function: PhantomData,
    }
  }
}
