use crate::panel::cache::devtools_cache::DevtoolsCache;
use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::devtools_panel_kind::DevtoolsPanelKind;
use crate::panel::property::devtools_property_list::DevtoolsPropertyList;
use crate::panel::table::devtools_table_view::DevtoolsTableView;

/// Panel of the game's caches, drawn from a `DevtoolsCache`: the facts of all of them, then a table of their stores.
#[derive(Debug, Default)]
pub struct DevtoolsCachePanel {
  cache: DevtoolsCache,
}

impl DevtoolsCachePanel {
  /// Shown in place of the table without a store.
  const NO_STORES: &'static str = "no stores";

  pub fn get_cache(&self) -> &DevtoolsCache {
    &self.cache
  }

  /// Returns the panel data for the game to fill.
  pub fn get_cache_mut(&mut self) -> &mut DevtoolsCache {
    &mut self.cache
  }
}

impl DevtoolsPanel for DevtoolsCachePanel {
  fn get_kind(&self) -> DevtoolsPanelKind {
    DevtoolsPanelKind::Cache
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    DevtoolsPropertyList::show(ui, &self.cache.properties);
    ui.separator();
    DevtoolsTableView::show(ui, &self.cache.stores, Self::NO_STORES);
  }
}
