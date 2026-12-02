use std::collections::BTreeMap;
use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};

use crate::registry::hook_entry::HookEntry;
use crate::registry::hook_kind::HookKind;
use crate::registry::hook_listing::HookListing;
use crate::registry::hook_point::HookPoint;

/// Registry of every game hook point by name, through which systems call behaviour mods may change. Systems register
/// Rust defaults at build time and read the entry each time they act; scripts replace entries by name, keeping the old
/// one to wrap. Function types are checked on every read and replacement. Events are notified in id order from an
/// `EventBuffer`; guards may refuse; modifiers may change values; condlist conditions and effects use X-Ray's script
/// table names (`xr_conditions.<name>`, `xr_effects.<name>`).
#[derive(Clone, Default)]
pub struct HookRegistry {
  entries: BTreeMap<String, HookEntry>,
}

impl HookRegistry {
  /// Registers `point` with default `function`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the point is already registered.
  pub fn register<H>(&mut self, point: &HookPoint<H>, function: Arc<H>) -> XrfResult<()>
  where
    H: ?Sized + Send + Sync + 'static,
  {
    self.register_named(point.name, point.kind, function)
  }

  /// Registers runtime-named point `name` of `kind`, such as a condlist function, with default `function`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the point is already registered.
  pub fn register_named<H>(&mut self, name: &str, kind: HookKind, function: Arc<H>) -> XrfResult<()>
  where
    H: ?Sized + Send + Sync + 'static,
  {
    if self.entries.contains_key(name) {
      return Err(XrfError::new_invalid_error(format!(
        "Hook '{name}' is registered already"
      )));
    }

    self.entries.insert(
      String::from(name),
      HookEntry {
        kind,
        function: Arc::new(function),
        is_replaced: false,
      },
    );

    Ok(())
  }

  /// Replaces point `name`'s function with `function` and returns the old one for wrapping; the point no longer lists
  /// as default.
  ///
  /// # Errors
  ///
  /// Returns a not found error for an unknown point, and an invalid error for a mismatched function type.
  pub fn replace<H>(&mut self, name: &str, function: Arc<H>) -> XrfResult<Arc<H>>
  where
    H: ?Sized + Send + Sync + 'static,
  {
    let entry: &mut HookEntry = self
      .entries
      .get_mut(name)
      .ok_or_else(|| XrfError::new_not_found_error(format!("No hook '{name}' to replace")))?;
    let previous: Arc<H> = entry
      .function
      .downcast_ref::<Arc<H>>()
      .cloned()
      .ok_or_else(|| XrfError::new_invalid_error(format!("Hook '{name}' takes a function of another type")))?;

    entry.function = Arc::new(function);
    entry.is_replaced = true;

    Ok(previous)
  }

  /// Returns `point`'s current function.
  ///
  /// # Errors
  ///
  /// Returns a not found error when the point was never registered, a game setup fault.
  pub fn get<H>(&self, point: &HookPoint<H>) -> XrfResult<Arc<H>>
  where
    H: ?Sized + Send + Sync + 'static,
  {
    self
      .find(point.name)
      .ok_or_else(|| XrfError::new_not_found_error(format!("Hook '{}' is not registered", point.name)))
  }

  /// Returns point `name`'s current function; `None` when unknown or of another type.
  pub fn find<H>(&self, name: &str) -> Option<Arc<H>>
  where
    H: ?Sized + Send + Sync + 'static,
  {
    self.entries.get(name)?.function.downcast_ref::<Arc<H>>().cloned()
  }

  /// Returns point `name`'s kind, if known.
  pub fn get_kind(&self, name: &str) -> Option<HookKind> {
    self.entries.get(name).map(|entry| entry.kind)
  }

  /// Lists every point in name order with kind and default status.
  pub fn list(&self) -> Vec<HookListing> {
    self
      .entries
      .iter()
      .map(|(name, entry)| HookListing {
        name: name.clone(),
        kind: entry.kind,
        is_default: !entry.is_replaced,
      })
      .collect()
  }

  /// Returns the point count.
  pub fn len(&self) -> usize {
    self.entries.len()
  }

  pub fn is_empty(&self) -> bool {
    self.entries.is_empty()
  }
}

impl Debug for HookRegistry {
  /// Formats points by name with kinds, without functions.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_map()
      .entries(self.entries.iter().map(|(name, entry)| (name, entry.kind)))
      .finish()
  }
}
