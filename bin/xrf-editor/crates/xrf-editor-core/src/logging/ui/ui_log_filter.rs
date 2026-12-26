use env_filter::Filter;
use log::{Level, Metadata, Record};
use xrf_logging::LogFilter;

use crate::logging::ui::UiLog;

/// Backend's filter rules applied to UI records, with the most verbose level any of them can be written at.
pub(super) struct UiLogFilter {
  filter: Filter,
  level: Option<Level>,
}

impl UiLogFilter {
  /// Levels the webview logs at, most verbose first.
  const LEVELS: [Level; 4] = [Level::Debug, Level::Info, Level::Warn, Level::Error];

  /// Creates the UI log's filter from `rules`.
  pub(super) fn new(rules: &LogFilter) -> Self {
    let filter: Filter = rules.build_filter();
    let level: Option<Level> = Self::find_level(&filter, &rules.list_names());

    Self { filter, level }
  }

  /// Returns the most verbose level any UI record can pass at, or `None`. It may be too verbose but never too strict;
  /// [`Self::matches`] decides each record.
  pub(super) fn get_level(&self) -> Option<Level> {
    self.level
  }

  /// Returns whether `record` is written.
  pub(super) fn matches(&self, record: &Record<'_>) -> bool {
    self.filter.matches(record)
  }

  /// Finds the most verbose level at which `filter` passes some UI record, given the directive `names` of its rules.
  ///
  /// The directive with the longest name that prefixes a record's target rules it. For a scoped target, that name
  /// either prefixes `xrf_ui::` or starts with it. Checking `xrf_ui`, `xrf_ui::` and every name starting with
  /// `xrf_ui::` therefore covers every directive that can rule a UI record.
  ///
  /// A `/` message filter is ignored, which can only make the level too verbose.
  fn find_level(filter: &Filter, names: &[&str]) -> Option<Level> {
    let scoped = names.iter().filter(|name| name.starts_with(UiLog::SCOPE_PREFIX));
    let targets: Vec<&str> = [UiLog::TARGET, UiLog::SCOPE_PREFIX]
      .into_iter()
      .chain(scoped.copied())
      .collect();

    Self::LEVELS.into_iter().find(|level| {
      targets
        .iter()
        .any(|target| filter.enabled(&Metadata::builder().level(*level).target(target).build()))
    })
  }
}
