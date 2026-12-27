use xrf_game_config::{Condlist, ConfigFile, ConfigIssues, ConfigReader};
use xrf_game_expression::Select;

use crate::condlist::condlist_converter::CondlistConverter;
use crate::smart::smart_respawn::SmartRespawn;

/// Config of a smart terrain from its `[smart_terrain]` section, in custom data or a `cfg` file, as
/// `se_smart_terrain:read_params` reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct SmartConfig {
  pub name: String,
  /// Kind for the simulation (`sim_type`): `default`, `base`, `resource` or `territory`.
  pub kind: String,
  /// Squad number given to its members (`squad_id`).
  pub squad_id: u32,
  /// Most squads it keeps (`max_population`, a condlist); 0 when absent, so it never respawns.
  pub max_population: Select<Option<String>>,
  /// Respawn sections (`respawn_params`) in engine order; empty for a smart terrain that never respawns.
  pub respawns: Vec<SmartRespawn>,
  /// Whether it only respawns squads and is never their target (`respawn_only_smart`).
  pub respawn_only: bool,
  /// Least distance to the actor for a respawn, 150 m by default (`respawn_radius`). Vanilla reads it but uses a
  /// constant 150 m.
  pub respawn_radius: f32,
  /// Game seconds between respawn attempts, 1,000 by default as in vanilla (`respawn_idle`).
  pub respawn_idle: f32,
  /// Distance at which a squad has arrived, 30 m by default (`arrive_dist`).
  pub arrive_distance: f32,
  /// Whether it is a monster lair (`mutant_lair`). `no_mutant` keeps monsters away.
  pub mutant_lair: bool,
  pub no_mutant: bool,
}

impl SmartConfig {
  /// Section of custom data with the config.
  pub const SECTION: &'static str = "smart_terrain";

  /// Valid kinds of `sim_type` (`smart_terrain.valid_territory`).
  pub const KINDS: [&'static str; 4] = ["default", "base", "resource", "territory"];

  /// Default of `respawn_radius`, in metres.
  const RESPAWN_RADIUS: f32 = 150.0;
  const RESPAWN_IDLE: f32 = 1_000.0;
  const ARRIVE_DISTANCE: f32 = 30.0;

  /// Reads the config of smart terrain `name` from `file`, its custom data or `cfg` file.
  ///
  /// Returns `None` with an issue when `[smart_terrain]` is missing, the kind is unknown, or a respawn section or
  /// condlist does not read.
  pub(crate) fn read(
    name: &str,
    file: &ConfigFile,
    condlists: &mut CondlistConverter<'_>,
    issues: &mut ConfigIssues,
  ) -> Option<Self> {
    let mut section: ConfigReader<'_, '_> = file.require_section(Self::SECTION, issues)?;
    let kind: String = section.read_or("sim_type", String::from("default"));

    if !Self::KINDS.contains(&kind.as_str()) {
      section.push_key("sim_type", format!("'{kind}' is none of {}", Self::KINDS.join(", ")));

      return None;
    }

    let max_population: Condlist = section.read_or_parse("max_population", "0")?;
    let mut smart: Self = Self {
      name: String::from(name),
      kind,
      squad_id: section.read_or("squad_id", 0),
      max_population: condlists.convert(&mut section, "max_population", &max_population)?,
      respawns: Vec::new(),
      respawn_only: section.read_or("respawn_only_smart", false),
      respawn_radius: section.read_or("respawn_radius", Self::RESPAWN_RADIUS),
      respawn_idle: section.read_or("respawn_idle", Self::RESPAWN_IDLE),
      arrive_distance: section.read_or("arrive_dist", Self::ARRIVE_DISTANCE),
      mutant_lair: section.read_or("mutant_lair", false),
      no_mutant: section.read_or("no_mutant", false),
    };
    // An empty `respawn_params` is the same as a missing one: the smart terrain never respawns.
    let params: Option<&str> = section.get_text("respawn_params").filter(|params| !params.is_empty());

    if let Some(params) = params {
      smart.respawns = Self::read_respawns(file, params, condlists, issues)?;
    }

    Some(smart)
  }

  /// Reads the respawn sections listed in section `params`, as `check_respawn_params` does. Returns `None` with an
  /// issue when a section is missing or lacks squads or a count.
  fn read_respawns(
    file: &ConfigFile,
    params: &str,
    condlists: &mut CondlistConverter<'_>,
    issues: &mut ConfigIssues,
  ) -> Option<Vec<SmartRespawn>> {
    let names: Vec<&str> = file.require_section(params, issues)?.get_keys();

    names
      .into_iter()
      .map(|name| {
        let mut section: ConfigReader<'_, '_> = file.require_section(name, issues)?;
        let squads: Vec<String> = section.read_names("spawn_squads");

        if squads.is_empty() {
          section.push_key("spawn_squads", "names no squad");

          return None;
        }

        let count: Condlist = section.require("spawn_num")?;

        Some(SmartRespawn {
          section: String::from(name),
          squads,
          count: condlists.convert(&mut section, "spawn_num", &count)?,
        })
      })
      .collect()
  }
}
