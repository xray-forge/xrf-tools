use xrf_collections::BTreeMap;
use xrf_game_config::{Condlist, ConfigReader};
use xrf_game_expression::Select;

use crate::condlist::condlist_converter::CondlistConverter;

/// Props of a simulation object as a squad's target, for a smart terrain, a squad section or the actor
/// (`simulation_objects_props.ltx` under `misc` or `managers\simulation`).
///
/// They are values by kind of target, such as `resource = 2`, and the availability condlist `sim_avail`, `true` when
/// absent.
#[derive(Clone, Debug, PartialEq)]
pub struct SimulationProps {
  pub available: Select<Option<String>>,
  pub values: BTreeMap<String, f32>,
}

impl SimulationProps {
  /// Key of the availability, the only prop that is not a number.
  const AVAILABLE_KEY: &'static str = "sim_avail";

  /// Reads the props of `section`. A value that is not a number is an issue and is skipped; an invalid `sim_avail`
  /// returns `None` with an issue.
  pub(crate) fn read(section: &mut ConfigReader<'_, '_>, condlists: &mut CondlistConverter<'_>) -> Option<Self> {
    let available: Condlist = section.read_or_parse(Self::AVAILABLE_KEY, "true")?;

    Some(Self {
      available: condlists.convert(section, Self::AVAILABLE_KEY, &available)?,
      values: section.read_all(&[Self::AVAILABLE_KEY]),
    })
  }
}
