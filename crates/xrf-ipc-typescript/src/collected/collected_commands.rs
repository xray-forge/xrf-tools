use specta::Types;
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};

use crate::collected::SpectaCommand;

/// Commands of every plugin, with the types they reference.
#[derive(Default)]
pub(crate) struct CollectedCommands {
  pub types: Types,
  /// Commands by plugin name, in the order the builder registered them.
  pub plugins: BTreeMap<String, Vec<SpectaCommand>>,
}

impl CollectedCommands {
  /// Returns the commands of `plugin`.
  ///
  /// # Errors
  ///
  /// Returns an error when the plugin exported nothing, which means its builder has another plugin name than its
  /// surface.
  pub(crate) fn find_commands(&self, plugin: &str) -> XrfResult<&[SpectaCommand]> {
    self
      .plugins
      .get(plugin)
      .map(Vec::as_slice)
      .ok_or_else(|| XrfError::invalid(format!("Plugin `{plugin}` exported no commands under its own name")))
  }
}
