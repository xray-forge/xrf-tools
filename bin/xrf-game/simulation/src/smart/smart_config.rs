use xrf_game_config::{Condlist, ConfigFile, ConfigIssues, ConfigReader};

use crate::smart::smart_respawn::SmartRespawn;

/// Smart terrain config from its `[smart_terrain]` section, as `se_smart_terrain:read_params` reads it from custom data
/// or a `cfg` file: kind, squad capacity and respawn.
#[derive(Clone, Debug, PartialEq)]
pub struct SmartConfig {
  pub name: String,
  /// Simulation kind (`sim_type`: `default`, `base`, `resource`, `territory`).
  pub kind: String,
  /// Squad number its members take (`squad_id`).
  pub squad_id: u32,
  /// Maximum squads (`max_population`, a condlist); 0 when absent, so it never respawns.
  pub max_population: Condlist,
  /// Respawn sections (`respawn_params`) in engine order; empty when it never respawns.
  pub respawns: Vec<SmartRespawn>,
  /// Whether it only respawns and is never a squad target (`respawn_only_smart`).
  pub respawn_only: bool,
  /// Minimum actor distance for respawning (`respawn_radius`, 150 m; vanilla read it but used a constant 150 m).
  pub respawn_radius: f32,
  /// Game seconds between respawn tries (`respawn_idle`; vanilla's 1,000 when absent).
  pub respawn_idle: f32,
  /// Arrival distance for squads (`arrive_dist`, 30 m).
  pub arrive_distance: f32,
  /// Whether it is a monster lair (`mutant_lair`); `no_mutant` keeps monsters away.
  pub mutant_lair: bool,
  pub no_mutant: bool,
}

impl SmartConfig {
  /// Custom data section configuring a smart terrain.
  pub const SECTION: &'static str = "smart_terrain";

  /// Valid `sim_type` kinds (`smart_terrain.valid_territory`).
  pub const KINDS: [&'static str; 4] = ["default", "base", "resource", "territory"];

  /// Vanilla's `respawn_radius` default; `RESPAWN_IDLE` and `ARRIVE_DISTANCE` follow.
  const RESPAWN_RADIUS: f32 = 150.0;
  const RESPAWN_IDLE: f32 = 1_000.0;
  const ARRIVE_DISTANCE: f32 = 30.0;

  /// Reads smart `name`'s config from `file` (custom data or `cfg` file); `None` with an issue without
  /// `[smart_terrain]`, with an unknown kind, or with an unreadable respawn section or condlist.
  pub fn read(name: &str, file: &ConfigFile, issues: &mut ConfigIssues) -> Option<Self> {
    let mut section: ConfigReader<'_, '_> = file.require_section(Self::SECTION, issues)?;
    let kind: String = section.read_or("sim_type", String::from("default"));

    if !Self::KINDS.contains(&kind.as_str()) {
      section.push_key("sim_type", format!("'{kind}' is none of {}", Self::KINDS.join(", ")));

      return None;
    }

    let mut smart: Self = Self {
      name: String::from(name),
      kind,
      squad_id: section.read_or("squad_id", 0),
      max_population: section.read_or_parse("max_population", "0")?,
      respawns: Vec::new(),
      respawn_only: section.read_or("respawn_only_smart", false),
      respawn_radius: section.read_or("respawn_radius", Self::RESPAWN_RADIUS),
      respawn_idle: section.read_or("respawn_idle", Self::RESPAWN_IDLE),
      arrive_distance: section.read_or("arrive_dist", Self::ARRIVE_DISTANCE),
      mutant_lair: section.read_or("mutant_lair", false),
      no_mutant: section.read_or("no_mutant", false),
    };
    // An empty `respawn_params` is a smart that never respawns, as one that names none.
    let params: Option<&str> = section.get_text("respawn_params").filter(|params| !params.is_empty());

    if let Some(params) = params {
      smart.respawns = Self::read_respawns(file, params, issues)?;
    }

    Some(smart)
  }

  /// Reads the respawn sections `params` lists, as `check_respawn_params` does; `None` with an issue when a section is
  /// missing or lacks squads or count.
  fn read_respawns(file: &ConfigFile, params: &str, issues: &mut ConfigIssues) -> Option<Vec<SmartRespawn>> {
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

        Some(SmartRespawn {
          section: String::from(name),
          squads,
          count: section.require("spawn_num")?,
        })
      })
      .collect()
  }
}
