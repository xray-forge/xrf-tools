use serde::Serialize;
use xrf_environment::{EnvironmentCatalog, WeatherCycle, WeatherCycleKind};

/// Entry of a catalog cycle or effect in a list.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentCycleEntry {
  pub name: String,
  pub file: String,
  pub kind: WeatherCycleKind,
  pub keyframes: u32,
  /// Number of findings in its config.
  pub findings: u32,
}

impl EnvironmentCycleEntry {
  /// Creates the list entry of `cycle`, counting its findings in `catalog`.
  pub(crate) fn of(cycle: &WeatherCycle, catalog: &EnvironmentCatalog) -> Self {
    Self {
      file: cycle.file.clone(),
      findings: catalog.list_findings_of(&cycle.file).count() as u32,
      keyframes: cycle.keyframes.len() as u32,
      kind: cycle.kind,
      name: cycle.name.clone(),
    }
  }
}
