use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use crate::hook::hook_kind::HookKind;
use crate::hook::hook_listing::HookListing;

/// A hook a system calls its behaviour through, as a typed field of the system's hooks: the name scripts know it by,
/// its kind, the function it holds (`H`, a `dyn Fn`), and whether that is still the system's default. The game
/// resolves every hook once at its start, so a step calls the function it holds with no lookup and no type check.
pub struct Hook<H: ?Sized> {
  name: &'static str,
  kind: HookKind,
  function: Arc<H>,
  /// Cleared by the first replacement and never set again, even when the replacement wraps the default.
  is_default: bool,
}

impl<H: ?Sized> Hook<H> {
  /// Declares hook `name` of `kind` holding the system's `default`.
  pub fn new(name: &'static str, kind: HookKind, default: Arc<H>) -> Self {
    Self {
      name,
      kind,
      function: default,
      is_default: true,
    }
  }

  /// Returns the function the hook holds.
  pub fn get(&self) -> &H {
    &self.function
  }

  /// Replaces the function with `function` and returns the one it held, for wrapping; the hook no longer lists as
  /// default.
  pub fn replace(&mut self, function: Arc<H>) -> Arc<H> {
    self.is_default = false;

    std::mem::replace(&mut self.function, function)
  }

  /// Returns a handle on the function the hook holds, for a caller that lends the hooks' owner out while it calls.
  pub fn share(&self) -> Arc<H> {
    Arc::clone(&self.function)
  }

  pub fn get_name(&self) -> &'static str {
    self.name
  }

  /// Returns whether the hook still holds the system's default, so a seam can skip what only a replacement needs.
  pub fn is_default(&self) -> bool {
    self.is_default
  }

  /// Returns the hook's name, kind and whether it holds its default, without the function.
  pub fn get_listing(&self) -> HookListing {
    HookListing {
      name: String::from(self.name),
      kind: self.kind,
      is_default: self.is_default,
    }
  }
}

impl<H: ?Sized> Clone for Hook<H> {
  /// Shares the function the hook holds, so `H` need not be `Clone`.
  fn clone(&self) -> Self {
    Self {
      name: self.name,
      kind: self.kind,
      function: Arc::clone(&self.function),
      is_default: self.is_default,
    }
  }
}

impl<H: ?Sized> Debug for Hook<H> {
  /// Formats the name, kind and default state, without the function.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("Hook")
      .field("name", &self.name)
      .field("kind", &self.kind)
      .field("is_default", &self.is_default)
      .finish_non_exhaustive()
  }
}
