use std::path::PathBuf;

use xray_spawn::{ClsId, GraphLevel, SpawnFile};
use xrf_collections::{HashSet, OrderedMap};
use xrf_job::JobHandle;
use xrf_ltx::{Condlist, CondlistCondition, Ltx, Section};
use xrf_vfs::XrayLogicalPath;

use crate::project::dialogs::squads::dialog_squad_member::DialogSquadMember;
use crate::project::gamedata_config_visit::GamedataConfigVisit;
use crate::project::gamedata_project::GamedataProject;

/// Squads that a tree's configs spawn, and the NPC sections and profiles they need.
///
/// Configs spawn squads through `[start_position_<level>]` of `misc\simulation.ltx` when a new game starts, through the
/// `spawn_squads` of smart terrains, and through the `create_squad` effect. A squad places every NPC section in its
/// `npc` and one from its `npc_random`; a trader NPC gets its section's `character_profile`, or `default`.
/// `alife():create` asserts on an undeclared squad or NPC section (`F_entity_Create`).
///
/// Scripts also create squads by names picked at run time, which cannot be followed. The NPC sections of every other
/// `ON_OFF_S` section are therefore read too, and kept apart.
pub(crate) struct DialogSquadSpawns {
  /// First spawned squad and NPC section placing each profile.
  pub(crate) profiles: OrderedMap<String, DialogSquadMember>,
  /// Undeclared squads that configs spawn, with the path of the first config naming each.
  pub(crate) missing_squads: OrderedMap<String, PathBuf>,
  /// Undeclared NPC sections of spawned squads, with the first squad listing each.
  pub(crate) missing_members: Vec<DialogSquadMember>,
  /// Undeclared NPC sections listed only by squads that configs do not spawn, with the first squad listing each.
  pub(crate) unspawned_missing_members: Vec<DialogSquadMember>,
}

impl DialogSquadSpawns {
  const SIMULATION_PATH: &'static str = "configs\\misc\\simulation.ltx";
  const START_POSITION_PREFIX: &'static str = "start_position_";
  const SPAWN_SQUADS_KEY: &'static str = "spawn_squads";
  const CREATE_SQUAD_EFFECT: &'static str = "create_squad";
  const MEMBER_KEYS: [&'static str; 2] = ["npc", "npc_random"];
  const CLASS_KEY: &'static str = "class";
  const PROFILE_KEY: &'static str = "character_profile";
  /// Profile that `CSE_ALifeTraderAbstract` gives an NPC whose section names none.
  const DEFAULT_PROFILE: &'static str = "default";

  /// Reads the squads that the tree's configs spawn and `system` declares, looking up their sections in `system`.
  pub(crate) fn read(project: &GamedataProject, system: &Ltx, job: &JobHandle) -> Self {
    let mut spawned: OrderedMap<String, PathBuf> = Self::list_started(project);

    // The LTX check reports a config that does not resolve.
    for GamedataConfigVisit { path, outcome } in project.visit_configs(job, |ltx, _| Self::list_named(ltx)) {
      for squad in outcome.unwrap_or_default() {
        spawned.entry(squad).or_insert_with(|| path.clone());
      }
    }

    let mut spawns: Self = Self {
      profiles: OrderedMap::default(),
      missing_squads: OrderedMap::default(),
      missing_members: Vec::new(),
      unspawned_missing_members: Vec::new(),
    };
    let mut listed: HashSet<&str> = HashSet::new();

    for (squad, path) in &spawned {
      let Some(squad_section) = system.section(squad) else {
        spawns.missing_squads.insert(squad.clone(), path.clone());
        continue;
      };

      for npc in Self::list_members(squad_section).filter(|npc| listed.insert(npc)) {
        let member: DialogSquadMember = DialogSquadMember::new(squad, npc);

        match system.section(npc) {
          None => spawns.missing_members.push(member),
          Some(section) => {
            if let Some(profile) = Self::find_profile(section) {
              spawns.profiles.entry(profile).or_insert(member);
            }
          }
        }
      }
    }

    // The profiles of unspawned squads are judged with every section's `character_profile`, so only undeclared sections
    // remain.
    for (squad, squad_section) in system {
      if spawned.contains_key(squad) || !Self::is_squad(squad_section) {
        continue;
      }

      for npc in Self::list_members(squad_section).filter(|npc| listed.insert(npc)) {
        if system.section(npc).is_none() {
          spawns
            .unspawned_missing_members
            .push(DialogSquadMember::new(squad, npc));
        }
      }
    }

    spawns
  }

  /// Lists the squads that `misc\simulation.ltx` starts a new game with, with the file's reported path.
  ///
  /// `sim_board:fill_start_position` walks the levels of the game graph in id order and creates the squads of each
  /// `[start_position_<level>]`, stopping at the first level without one. Sections of other levels, such as vanilla's
  /// test levels, are never read, and neither is any section in a tree without a game graph.
  fn list_started(project: &GamedataProject) -> OrderedMap<String, PathBuf> {
    let Ok(path) = XrayLogicalPath::new(Self::SIMULATION_PATH) else {
      return OrderedMap::default();
    };
    let Ok(simulation) = project.ltx_project.read_resolution(&path) else {
      return OrderedMap::default();
    };
    let reported: PathBuf = project.ltx_project.path_of(&path);
    let mut started: OrderedMap<String, PathBuf> = OrderedMap::default();

    for level in Self::list_graph_levels(project) {
      let Some(section) = simulation
        .ltx
        .section(&format!("{}{level}", Self::START_POSITION_PREFIX))
      else {
        break;
      };

      for (squad, _) in section {
        started.entry(squad.to_owned()).or_insert_with(|| reported.clone());
      }
    }

    started
  }

  /// Lists the levels of the game graph in id order, from the first spawn file with a graph. The spawns check reports a
  /// spawn file that does not read.
  fn list_graph_levels(project: &GamedataProject) -> Vec<String> {
    for spawn_path in project.spawn_paths() {
      let Ok(spawn) = project.read_parsed(&spawn_path, SpawnFile::read_from_chunk) else {
        continue;
      };
      let mut levels: Vec<&GraphLevel> = spawn.graphs.levels.iter().collect();

      if levels.is_empty() {
        continue;
      }

      levels.sort_by_key(|level| level.id);

      return levels.into_iter().map(|level| level.name.clone()).collect();
    }

    Vec::new()
  }

  /// Lists the squads a config spawns, in `spawn_squads` or as the first parameter of `create_squad`.
  fn list_named(ltx: &Ltx) -> Vec<String> {
    let mut named: Vec<String> = Vec::new();

    for (_, section) in ltx {
      for (key, value) in section {
        if key == Self::SPAWN_SQUADS_KEY {
          named.extend(Self::split_names(value).map(str::to_owned));
        } else if value.contains(Self::CREATE_SQUAD_EFFECT)
          && let Ok(condlist) = Condlist::parse(value)
        {
          named.extend(
            condlist
              .branches
              .iter()
              .flat_map(|branch| &branch.effects)
              .filter_map(|effect| match effect {
                CondlistCondition::Function {
                  name,
                  parameters: Some(parameters),
                  ..
                } if name == Self::CREATE_SQUAD_EFFECT => parameters.first().map(|squad| squad.trim().to_owned()),
                _ => None,
              }),
          );
        }
      }
    }

    named
  }

  /// Lists the NPC sections of a squad section: its `npc`, then its `npc_random`.
  fn list_members(squad_section: &Section) -> impl Iterator<Item = &str> {
    Self::MEMBER_KEYS
      .iter()
      .filter_map(|key| squad_section.get(key))
      .flat_map(Self::split_names)
  }

  /// Splits a comma-separated list into trimmed, non-empty names.
  fn split_names(value: &str) -> impl Iterator<Item = &str> {
    value.split(',').map(str::trim).filter(|name| !name.is_empty())
  }

  /// Returns whether the section is a squad, which `sim_board:create_squad` can create.
  fn is_squad(section: &Section) -> bool {
    Self::find_class(section) == Some(ClsId::OnOffS)
  }

  /// Finds the engine class of a section; `None` when its `class` is missing or unknown.
  fn find_class(section: &Section) -> Option<ClsId> {
    section
      .get(Self::CLASS_KEY)
      .and_then(|class| ClsId::from_class_name(class.trim()))
  }

  /// Finds the profile an NPC section spawns with; `None` for a class that is not a trader.
  fn find_profile(section: &Section) -> Option<String> {
    matches!(Self::find_class(section)?, ClsId::AiStlS | ClsId::AiTrdS).then(|| {
      section
        .get(Self::PROFILE_KEY)
        .map(str::trim)
        .filter(|profile| !profile.is_empty())
        .unwrap_or(Self::DEFAULT_PROFILE)
        .to_owned()
    })
  }
}
