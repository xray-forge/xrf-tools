use xray_spawn::ClsId;
use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_config::{ConfigFile, ConfigIssue, ConfigIssues, ConfigReader, ConfigSource, ConfigValue, Severity};

use crate::character::simulation_creature::SimulationCreature;
use crate::condlist::condlist_converter::CondlistConverter;
use crate::config::simulation_config_parts::SimulationConfigParts;
use crate::props::simulation_props::SimulationProps;
use crate::smart::smart_config::SmartConfig;
use crate::smart::smart_spawn::SmartSpawn;
use crate::squad::squad_behaviour::SquadBehaviour;
use crate::squad::squad_description::SquadDescription;
use crate::start::start_squad::StartSquad;

/// Simulation data read once per game start: start and respawn squads, behaviour weights, simulation object props and
/// smart terrains.
///
/// An unreadable entry becomes an issue and is skipped.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SimulationConfig {
  squads: BTreeMap<String, SquadDescription>,
  behaviours: BTreeMap<String, SquadBehaviour>,
  props: BTreeMap<String, SimulationProps>,
  smarts: BTreeMap<String, SmartConfig>,
  start: Vec<StartSquad>,
  /// Class of every squad and member section, from the `class` key in `system.ltx`.
  classes: BTreeMap<String, ClsId>,
  /// Creature settings of every squad and member section with a known class.
  creatures: BTreeMap<String, SimulationCreature>,
  issues: ConfigIssues,
}

impl SimulationConfig {
  /// Places of the start squad config under `configs`: `misc`, then xrf-engine's `managers\simulation`. The first that
  /// exists is read (`ConfigSource::read_first`).
  pub const START_FILES: [&'static str; 2] = ["misc\\simulation.ltx", "managers\\simulation\\simulation.ltx"];

  /// Places of the squad behaviour config under `configs`.
  pub const BEHAVIOURS_FILES: [&'static str; 2] = [
    "misc\\squad_behaviours.ltx",
    "managers\\simulation\\squad_behaviours.ltx",
  ];

  /// Places of the simulation object props config under `configs`.
  pub const PROPS_FILES: [&'static str; 2] = [
    "misc\\simulation_objects_props.ltx",
    "managers\\simulation\\simulation_objects_props.ltx",
  ];

  /// Reads the simulation configs from `parts`.
  pub fn read(parts: SimulationConfigParts<'_>) -> Self {
    let SimulationConfigParts {
      configs,
      facts,
      levels,
      smarts,
    } = parts;
    let mut config: Self = Self::default();
    let mut condlists: CondlistConverter<'_> = CondlistConverter::new(facts);

    config.behaviours = config.read_sections(configs, &Self::BEHAVIOURS_FILES, |section| {
      Some(SquadBehaviour::read(section))
    });
    config.props = config.read_sections(configs, &Self::PROPS_FILES, |section| {
      SimulationProps::read(section, &mut condlists)
    });

    for smart in smarts {
      if let Some(read) = config.read_smart(configs, smart, &mut condlists) {
        config.smarts.insert(smart.name.clone(), read);
      }
    }

    if let Some(file) = config.read_first(configs, &Self::START_FILES) {
      config.start = config.read_start(&file, levels);
    }

    config.read_squads(configs.get_system(), &mut condlists);
    condlists.report(&mut config.issues);
    config
  }

  pub fn get_squad(&self, section: &str) -> Option<&SquadDescription> {
    self.squads.get(section)
  }

  /// Returns the class of a squad or member section.
  pub fn get_class(&self, section: &str) -> Option<&ClsId> {
    self.classes.get(section)
  }

  /// Returns the creature settings of a member section, or `None` when its class is not known.
  pub fn get_creature(&self, section: &str) -> Option<&SimulationCreature> {
    self.creatures.get(section)
  }

  /// Returns every squad section named by the start or a respawn.
  pub fn get_squads(&self) -> &BTreeMap<String, SquadDescription> {
    &self.squads
  }

  pub fn get_behaviour(&self, section: &str) -> Option<&SquadBehaviour> {
    self.behaviours.get(section)
  }

  /// Returns the number of behaviour sections read.
  pub fn count_behaviours(&self) -> usize {
    self.behaviours.len()
  }

  pub fn get_props(&self, section: &str) -> Option<&SimulationProps> {
    self.props.get(section)
  }

  /// Returns the number of props sections read.
  pub fn count_props(&self) -> usize {
    self.props.len()
  }

  pub fn get_smart(&self, name: &str) -> Option<&SmartConfig> {
    self.smarts.get(name)
  }

  /// Returns every smart terrain config by name.
  pub fn get_smarts(&self) -> &BTreeMap<String, SmartConfig> {
    &self.smarts
  }

  /// Returns the new game's start squads in creation order.
  pub fn get_start(&self) -> &[StartSquad] {
    &self.start
  }

  /// Returns the read issues.
  pub fn get_issues(&self) -> &ConfigIssues {
    &self.issues
  }

  /// Reads the first of `paths` that exists. Returns `None` with an issue naming all of them when none exists or that
  /// one does not resolve.
  fn read_first(&mut self, source: &dyn ConfigSource, paths: &[&str]) -> Option<ConfigFile> {
    source
      .read_first(paths)
      .inspect_err(|error| {
        self
          .issues
          .push_file(&paths.join(" or "), format!("does not read: {error}"));
      })
      .ok()
  }

  /// Reads every section of the first of `paths` that exists with `read`. Failures are issues.
  fn read_sections<T>(
    &mut self,
    source: &dyn ConfigSource,
    paths: &[&str],
    mut read: impl FnMut(&mut ConfigReader<'_, '_>) -> Option<T>,
  ) -> BTreeMap<String, T> {
    let Some(file) = self.read_first(source, paths) else {
      return BTreeMap::new();
    };
    let names: Vec<&str> = file.get_section_names().collect();

    names
      .into_iter()
      .filter_map(|name| {
        let mut section: ConfigReader<'_, '_> = file.read_section(name, &mut self.issues)?;

        read(&mut section).map(|value| (String::from(name), value))
      })
      .collect()
  }

  /// Reads a smart terrain's config from its custom data or its `cfg` file, or returns `None` with an issue when it
  /// does not read.
  fn read_smart(
    &mut self,
    source: &dyn ConfigSource,
    smart: &SmartSpawn,
    condlists: &mut CondlistConverter<'_>,
  ) -> Option<SmartConfig> {
    let origin: String = format!("custom data of smart terrain '{}'", smart.name);
    let custom: ConfigFile = match ConfigFile::parse(&origin, &smart.custom_data) {
      Ok(custom) => custom,
      Err(error) => {
        self.issues.push_file(&origin, format!("does not read: {error}"));

        return None;
      }
    };
    let cfg: Option<String> = custom
      .read_section(SmartConfig::SECTION, &mut self.issues)
      .and_then(|mut section| section.read("cfg"));
    let file: ConfigFile = match cfg {
      Some(cfg) => match source.read_file(&cfg) {
        Ok(file) => file,
        Err(error) => {
          self
            .issues
            .push_file(&origin, format!("names cfg {cfg}, which does not read: {error}"));

          return None;
        }
      },
      None => custom,
    };

    SmartConfig::read(&smart.name, &file, condlists, &mut self.issues)
  }

  /// Reads the start squads from vanilla's `[start_position_<level>]` sections in graph order, one line for a squad and
  /// its smarts.
  ///
  /// `sim_board:fill_start_position` stopped at the first missing level; here it is skipped. Trees without these
  /// sections have a section for each smart, one line for a squad and its count.
  fn read_start(&mut self, file: &ConfigFile, levels: &[String]) -> Vec<StartSquad> {
    let mut lines: Vec<StartSquad> = Vec::new();
    let mut is_vanilla: bool = false;

    for level in levels {
      let name: String = format!("start_position_{level}");
      let Some(section) = file.read_section(&name, &mut self.issues) else {
        continue;
      };

      is_vanilla = true;

      for squad in section.get_keys() {
        for smart in section.read_names(squad) {
          lines.push(StartSquad {
            squad: String::from(squad),
            smart,
          });
        }
      }
    }

    if !is_vanilla {
      let smarts: Vec<String> = self.smarts.keys().cloned().collect();

      for smart in &smarts {
        let Some(mut section) = file.read_section(smart, &mut self.issues) else {
          continue;
        };

        for squad in section.get_keys() {
          // A line without a count is one squad.
          let count: u32 = match section.get_text(squad) {
            Some(text) if !text.is_empty() => u32::parse(text).unwrap_or_else(|reason| {
              section.push_key(squad, format!("{reason}; one squad starts"));

              1
            }),
            _ => 1,
          };

          for _ in 0..count {
            lines.push(StartSquad {
              squad: String::from(squad),
              smart: smart.clone(),
            });
          }
        }
      }
    }

    lines
      .into_iter()
      .filter(|line| self.has_smart(file.get_path(), line))
      .collect()
  }

  /// Returns whether the smart terrain of a start squad has a config. Adds an issue on the start file `path` when it
  /// does not, where vanilla aborts.
  fn has_smart(&mut self, path: &str, line: &StartSquad) -> bool {
    if self.smarts.contains_key(&line.smart) {
      return true;
    }

    self.issues.push(ConfigIssue {
      file: String::from(path),
      section: None,
      key: Some(line.squad.clone()),
      message: format!("names smart terrain '{}', which has no config", line.smart),
      severity: Severity::Failure,
    });

    false
  }

  /// Reads from `system` every squad section named by the start and the respawns, with an issue for each missing squad
  /// or member.
  fn read_squads(&mut self, system: &ConfigFile, condlists: &mut CondlistConverter<'_>) {
    let names: BTreeSet<String> = self
      .start
      .iter()
      .map(|start| start.squad.clone())
      .chain(
        self
          .smarts
          .values()
          .flat_map(|smart| smart.respawns.iter().flat_map(|respawn| respawn.squads.iter().cloned())),
      )
      .collect();

    for name in names {
      let Some(squad) = system
        .require_section(&name, &mut self.issues)
        .and_then(|mut section| SquadDescription::read(&mut section, condlists))
      else {
        continue;
      };

      if !self.read_class(system, &name) {
        continue;
      }

      for member in squad.members.iter().chain(&squad.random_members) {
        if !self.classes.contains_key(member) && !self.read_class(system, member) {
          self.issues.push(ConfigIssue {
            file: String::from(system.get_path()),
            section: Some(name.clone()),
            key: None,
            message: format!("names member [{member}], which has no class"),
            severity: Severity::Failure,
          });
        }
      }

      self.squads.insert(name, squad);
    }
  }

  /// Reads the class of `section` (as `F_entity_Create` does) and its creature settings. Returns whether the class is
  /// known, with an issue when it is not.
  fn read_class(&mut self, system: &ConfigFile, section: &str) -> bool {
    let Some(mut reader) = system.require_section(section, &mut self.issues) else {
      return false;
    };

    let creature: SimulationCreature = SimulationCreature::read(&mut reader);
    let Some(class) = reader.require::<String>("class") else {
      return false;
    };

    match ClsId::from_class_name(&class) {
      Some(class) => {
        self.classes.insert(String::from(section), class);
        self.creatures.insert(String::from(section), creature);

        true
      }
      None => {
        reader.push_key("class", format!("{class} is a class the game does not know"));

        false
      }
    }
  }
}
