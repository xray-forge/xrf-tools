use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use crate::hook::hook_kind::HookKind;
use crate::hook::hook_listing::HookListing;

/// Replaceable function of a system (`H`, a `dyn Fn`), kept as a typed field with the name and kind scripts see.
///
/// The game resolves every hook once at its start, so a step calls the function without a lookup or type check.
pub struct Hook<H: ?Sized> {
  name: &'static str,
  kind: HookKind,
  function: Arc<H>,
  /// Whether the hook was never replaced; a replacement that wraps the default clears it too.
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

  /// Returns the current function.
  pub fn get(&self) -> &H {
    &self.function
  }

  /// Replaces the function with `function` and returns the previous one, for wrapping; the hook is no longer default.
  pub fn replace(&mut self, function: Arc<H>) -> Arc<H> {
    self.is_default = false;

    std::mem::replace(&mut self.function, function)
  }

  /// Returns a shared handle to the function, for calls made while the hooks' owner is mutably borrowed.
  pub fn share(&self) -> Arc<H> {
    Arc::clone(&self.function)
  }

  pub fn get_name(&self) -> &'static str {
    self.name
  }

  /// Returns whether the hook still has the system's default, so callers can skip work only a replacement needs.
  pub fn is_default(&self) -> bool {
    self.is_default
  }

  /// Returns the hook's name, kind and default state, without the function.
  pub fn get_listing(&self) -> HookListing {
    HookListing {
      name: String::from(self.name),
      kind: self.kind,
      is_default: self.is_default,
    }
  }
}

impl<H: ?Sized> Clone for Hook<H> {
  /// Shares the function, so `H` need not be `Clone`.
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
