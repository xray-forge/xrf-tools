use std::time::SystemTime;

use xrf_cache::{AppCache, AppCacheStats, AppCacheStoreUsage, AppCacheUsage, DEFAULT_APP_CACHE_POLICY};
use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_devtools::{
  DevtoolsCache, DevtoolsCachePanel, DevtoolsPanel, DevtoolsProperty, DevtoolsTable, DevtoolsTableColumn,
};

use crate::devtools::game_cache_measurement::GameCacheMeasurement;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panel_source::GamePanelSource;

/// Game side of the Cache panel: what each store of the run's caches read and wrote, and what it holds on disk.
#[derive(Default)]
pub(crate) struct GameCachePanel {
  view: DevtoolsCachePanel,
  measurement: GameCacheMeasurement,
}

impl GameCachePanel {
  const MEBIBYTE: f64 = 1024.0 * 1024.0;

  /// Cell of a value that is not known.
  const UNKNOWN: &'static str = "-";

  /// State shown for a run that opened no caches.
  const OFF: &'static str = "off: every load derives its data again";

  #[cfg(test)]
  pub(crate) fn get_cache(&self) -> &DevtoolsCache {
    self.view.get_cache()
  }

  /// Creates the panel's contents from `cache` and what `measurement` last found on its disk.
  fn create_cache(cache: &AppCache, measurement: &GameCacheMeasurement) -> DevtoolsCache {
    let usage: Option<&AppCacheUsage> = measurement.get_usage();
    let mut properties: Vec<DevtoolsProperty> = vec![
      Self::create_property("State", "on"),
      Self::create_property("Directory", cache.get_root().display().to_string()),
    ];

    match (usage, measurement.get_failure()) {
      (_, Some(reason)) => properties.push(Self::create_property("On disk", format!("not measured: {reason}"))),
      (Some(usage), None) => {
        let bytes: u64 = usage.stores.values().map(|store| store.bytes).sum();

        properties.push(Self::create_property(
          "On disk",
          format!(
            "{} of {} MiB",
            Self::format_size(bytes),
            DEFAULT_APP_CACHE_POLICY.size_limit >> 20
          ),
        ));
        properties.push(Self::create_property(
          "Last prune",
          Self::describe_prune(usage.last_prune),
        ));
      }
      (None, None) => properties.push(Self::create_property("On disk", "measuring")),
    }

    DevtoolsCache {
      properties,
      stores: Self::create_stores(&cache.get_stats(), usage),
    }
  }

  /// Creates a row for each store that the run opened or that is on disk.
  fn create_stores(stats: &BTreeMap<String, AppCacheStats>, usage: Option<&AppCacheUsage>) -> DevtoolsTable {
    let mut table: DevtoolsTable = DevtoolsTable::new(vec![
      DevtoolsTableColumn::text("store"),
      DevtoolsTableColumn::number("hits"),
      DevtoolsTableColumn::number("refused"),
      DevtoolsTableColumn::number("misses"),
      DevtoolsTableColumn::number("derive s"),
      DevtoolsTableColumn::number("read MiB"),
      DevtoolsTableColumn::number("writes"),
      DevtoolsTableColumn::number("written MiB"),
      DevtoolsTableColumn::number("failed"),
      DevtoolsTableColumn::number("entries"),
      DevtoolsTableColumn::number("disk MiB"),
    ]);
    let names: BTreeSet<&String> = stats
      .keys()
      .chain(usage.into_iter().flat_map(|usage| usage.stores.keys()))
      .collect();

    for name in names {
      let counted: AppCacheStats = stats.get(name).copied().unwrap_or_default();
      // A store without a directory holds nothing yet.
      let held: Option<AppCacheStoreUsage> = usage.map(|usage| usage.stores.get(name).copied().unwrap_or_default());

      table.push(vec![
        name.clone(),
        counted.hits.to_string(),
        counted.refused.to_string(),
        counted.misses.to_string(),
        format!("{:.2}", counted.derive_time.as_secs_f64()),
        Self::format_size(counted.read_bytes),
        counted.writes.to_string(),
        Self::format_size(counted.written_bytes),
        (counted.failed_reads + counted.failed_writes).to_string(),
        held.map_or_else(|| String::from(Self::UNKNOWN), |held| held.entries.to_string()),
        held.map_or_else(|| String::from(Self::UNKNOWN), |held| Self::format_size(held.bytes)),
      ]);
    }

    table
  }

  fn create_property(label: &str, value: impl Into<String>) -> DevtoolsProperty {
    DevtoolsProperty {
      label: String::from(label),
      value: value.into(),
    }
  }

  /// Formats `bytes` as mebibytes.
  fn format_size(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / Self::MEBIBYTE)
  }

  /// Describes how long ago the caches were pruned.
  fn describe_prune(last: Option<SystemTime>) -> String {
    let Some(last) = last else {
      return String::from("never");
    };
    let hours: u64 = last.elapsed().unwrap_or_default().as_secs() / 3600;

    match hours {
      0 => String::from("within the hour"),
      1..48 => format!("{hours} h ago"),
      _ => format!("{} days ago", hours / 24),
    }
  }
}

impl GamePanelSource for GameCachePanel {
  fn lend_view(&mut self) -> &mut dyn DevtoolsPanel {
    &mut self.view
  }

  fn fill(&mut self, context: &GamePanelContext<'_>) {
    *self.view.get_cache_mut() = match context.cache {
      Some(cache) => {
        self.measurement.follow(cache, context.now);

        Self::create_cache(cache, &self.measurement)
      }
      None => DevtoolsCache {
        properties: vec![Self::create_property("State", Self::OFF)],
        stores: DevtoolsTable::default(),
      },
    };
  }

  fn shut(&mut self) {
    self.measurement = GameCacheMeasurement::default();
  }
}
