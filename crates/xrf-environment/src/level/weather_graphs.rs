use serde::Serialize;
use xrf_engine_target::XrayEngine;
use xrf_ltx::{Ltx, Section, read_engine_float, scan_engine_float};

use crate::level::atmosfear_cycle::AtmosfearCycle;
use crate::level::weather_graph::WeatherGraph;
use crate::level::weather_graph_state::WeatherGraphState;

/// `environment\dynamic_weather_graphs.ltx`, which the weather scripts pick a level's cycle from; the engine never
/// reads it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherGraphs {
  /// Every section whose lines are all states and weights.
  pub graphs: Vec<WeatherGraph>,
  /// Atmosfear's states and their cycles, on the extended engine.
  pub atmosfear: Vec<AtmosfearCycle>,
}

impl WeatherGraphs {
  /// The `weathers` value that has Atmosfear pick a level's cycle.
  pub const ATMOSFEAR: &'static str = "atmosfear";
  /// The section listing Atmosfear's states.
  const ATMOSFEAR_CYCLES: &'static str = "weather_cycles";

  /// Reads the graphs, and on the extended engine Atmosfear's states.
  pub(crate) fn read(ltx: &Ltx, engine: XrayEngine) -> Self {
    let graphs: Vec<WeatherGraph> = ltx
      .iter()
      .filter(|(name, section)| !name.is_empty() && !section.is_empty() && Self::is_graph(section))
      .map(|(name, section)| WeatherGraph {
        name: name.to_owned(),
        states: section
          .iter()
          .map(|(state, weight)| WeatherGraphState {
            state: state.to_owned(),
            weight: read_engine_float(weight),
          })
          .collect(),
      })
      .collect();

    let atmosfear: Vec<AtmosfearCycle> = match (engine, ltx.section(Self::ATMOSFEAR_CYCLES)) {
      (XrayEngine::Extended, Some(states)) => states
        .iter()
        .map(|(state, _)| AtmosfearCycle {
          presets: ltx
            .section(&format!("cycle_{state}"))
            .map(|presets| presets.iter().map(|(cycle, _)| cycle.to_owned()).collect())
            .unwrap_or_default(),
          state: state.to_owned(),
        })
        .collect(),
      _ => Vec::new(),
    };

    Self { graphs, atmosfear }
  }

  /// Returns the graph of a name.
  pub fn find_graph(&self, name: &str) -> Option<&WeatherGraph> {
    self.graphs.iter().find(|graph| graph.name == name)
  }

  /// Returns whether a section is a graph: every line a state and a number.
  fn is_graph(section: &Section) -> bool {
    section.iter().all(|(_, weight)| {
      let weight: &str = weight.trim();

      scan_engine_float(weight).is_some_and(|(_, used)| used == weight.len())
    })
  }
}
