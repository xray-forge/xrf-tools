use crate::panel::property::devtools_property::DevtoolsProperty;
use crate::panel::table::devtools_table::DevtoolsTable;

/// Contents of the Cache panel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DevtoolsCache {
  /// Facts of the caches as a whole, such as their directory and size.
  pub properties: Vec<DevtoolsProperty>,
  /// One row per store.
  pub stores: DevtoolsTable,
}
