use std::collections::BTreeMap;

use xrf_game_config::{Condlist, ConfigReader};

/// Simulation object target props (`simulation_objects_props.ltx` under `misc` or `managers\simulation`, per smart
/// terrain, squad section or actor): target kind values such as `resource = 2`, and availability (`sim_avail`, a
/// condlist, `true` when absent).
#[derive(Clone, Debug, PartialEq)]
pub struct SimulationProps {
  pub available: Condlist,
  pub values: BTreeMap<String, f32>,
}

impl SimulationProps {
  /// Availability key, the only non-numeric prop.
  const AVAILABLE_KEY: &'static str = "sim_avail";

  /// Reads `section`'s props; non-numeric values are issues and skipped, and an invalid `sim_avail` condlist returns
  /// `None` with an issue.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Option<Self> {
    Some(Self {
      available: section.read_or_parse(Self::AVAILABLE_KEY, "true")?,
      values: section.read_all(&[Self::AVAILABLE_KEY]),
    })
  }
}
