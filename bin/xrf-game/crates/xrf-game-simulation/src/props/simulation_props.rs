use xrf_collections::BTreeMap;
use xrf_game_config::{Condlist, ConfigReader};

/// Props of a simulation object as a squad's target, for a smart terrain, a squad section or the actor
/// (`simulation_objects_props.ltx` under `misc` or `managers\simulation`).
///
/// They are values by kind of target, such as `resource = 2`, and the availability condlist `sim_avail`, `true` when
/// absent.
#[derive(Clone, Debug, PartialEq)]
pub struct SimulationProps {
  pub available: Condlist,
  pub values: BTreeMap<String, f32>,
}

impl SimulationProps {
  /// Key of the availability, the only prop that is not a number.
  const AVAILABLE_KEY: &'static str = "sim_avail";

  /// Reads the props of `section`. A value that is not a number is an issue and is skipped; an invalid `sim_avail`
  /// returns `None` with an issue.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Option<Self> {
    Some(Self {
      available: section.read_or_parse(Self::AVAILABLE_KEY, "true")?,
      values: section.read_all(&[Self::AVAILABLE_KEY]),
    })
  }
}
