use serde::Serialize;
use xrf_environment::{EnvironmentCatalog, EnvironmentFinding, WeatherCycle, WeatherCycleKind, WeatherDescriptor};

/// Cycle or effect as the engine loads it, with its config findings.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelWeatherCycle {
  pub name: String,
  pub file: String,
  pub kind: WeatherCycleKind,
  /// Keyframes sorted by time, excluding names the engine refuses.
  pub keyframes: Vec<WeatherDescriptor>,
  pub findings: Vec<EnvironmentFinding>,
}

impl LevelWeatherCycle {
  /// Loads `cycle` as `catalog`'s engine does, with its config findings.
  pub(crate) fn of(cycle: &WeatherCycle, catalog: &EnvironmentCatalog) -> Self {
    Self {
      file: cycle.file.clone(),
      findings: catalog.list_findings_of(&cycle.file).cloned().collect(),
      kind: cycle.kind,
      name: cycle.name.clone(),
      keyframes: cycle.list_descriptors(catalog.engine),
    }
  }
}
