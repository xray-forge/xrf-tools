use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};

use crate::config::armor_config::ArmorConfig;
use crate::config::bone_hit_scales::BoneHitScales;
use crate::config::bone_protections::BoneProtections;
use crate::config::creature_condition::CreatureCondition;
use crate::config::creature_health_config::CreatureHealthConfig;
use crate::config::creature_section::CreatureSection;
use crate::config::hit_immunities::HitImmunities;
use crate::config::rank_immunity::RankImmunity;
use crate::config::skin_armor::SkinArmor;

/// Each section read so far by name, shared by every section naming it.
type SharedReadings<'f, T> = HashMap<&'f str, Arc<T>>;

/// What every creature section of a tree gives its hits, read once at a new game, the factor stalkers take hits by for
/// their rank, and what every outfit and helmet section gives the hits on its wearer.
#[derive(Debug, Default)]
pub struct HealthConfigs {
  creatures: HashMap<String, CreatureHealthConfig>,
  ranks: RankImmunity,
  armors: HashMap<String, ArmorConfig>,
}

impl HealthConfigs {
  /// The key only a living creature's condition section holds.
  const HEALTH_HIT_PART_KEY: &'static str = "health_hit_part";

  /// Reads every living creature's section of `system`: one naming an `immunities_sect` whose condition section holds
  /// the `health_hit_part` `CEntityCondition::LoadCondition` requires; and every outfit and helmet section, one holding
  /// a `hit_fraction_actor` and an `immunities_sect`. Missing keys are counted at info level and listed at debug.
  pub fn read(system: &ConfigFile) -> Self {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let ranks: RankImmunity = system
      .require_section(RankImmunity::SECTION, &mut issues)
      .map(|mut section| RankImmunity::read(&mut section))
      .unwrap_or_default();
    let mut immunities: SharedReadings<'_, HitImmunities> = HashMap::new();
    let mut hit_scales: SharedReadings<'_, BoneHitScales> = HashMap::new();
    let mut bones: SharedReadings<'_, BoneProtections> = HashMap::new();
    let mut creatures: HashMap<String, CreatureHealthConfig> = HashMap::new();
    let mut armors: HashMap<String, ArmorConfig> = HashMap::new();

    for name in system.get_section_names() {
      if let Some(armor) = Self::read_armor(system, name, (&mut immunities, &mut bones, &mut issues)) {
        armors.insert(String::from(name), armor);

        continue;
      }

      let Some(parts) = CreatureSection::find(system, name) else {
        continue;
      };
      let Some(condition) = system
        .read_section(parts.condition, &mut issues)
        .filter(|section| section.has(Self::HEALTH_HIT_PART_KEY))
        .map(|mut section| CreatureCondition::read(&mut section, parts.is_actor))
      else {
        continue;
      };
      let immunities: Arc<HitImmunities> = Arc::clone(immunities.entry(parts.immunities).or_insert_with(|| {
        let read: Option<HitImmunities> = system
          .require_section(parts.immunities, &mut issues)
          .map(|mut section| HitImmunities::read(&mut section));

        Arc::new(read.unwrap_or_default())
      }));
      let hit_scales: Arc<BoneHitScales> = parts.damage.map_or_else(Arc::default, |damage| {
        Arc::clone(hit_scales.entry(damage).or_insert_with(|| {
          let read: Option<BoneHitScales> = system
            .require_section(damage, &mut issues)
            .map(|section| BoneHitScales::read(&section));

          Arc::new(read.unwrap_or_default())
        }))
      });
      let skin: Option<SkinArmor> = parts.is_monster.then(|| {
        parts
          .protections
          .and_then(|protections| system.require_section(protections, &mut issues))
          .map(|mut section| SkinArmor::read(&mut section))
          .unwrap_or_default()
      });

      creatures.insert(
        String::from(name),
        CreatureHealthConfig {
          condition,
          immunities,
          hit_scales,
          skin,
        },
      );
    }

    log::info!(
      "Health: {} creature sections, {} outfit and helmet sections, {} keys missing, listed at debug level",
      creatures.len(),
      armors.len(),
      issues.len()
    );

    for issue in &issues {
      log::debug!("Health config: {issue}");
    }

    Self {
      creatures,
      ranks,
      armors,
    }
  }

  /// Reads section `name` of `system` as an outfit or helmet, sharing the `immunities` and `bones` sections already
  /// read; `None` for a section holding no `hit_fraction_actor` or no `immunities_sect`.
  fn read_armor<'f>(
    system: &'f ConfigFile,
    name: &'f str,
    (immunities, bones, issues): (
      &mut SharedReadings<'f, HitImmunities>,
      &mut SharedReadings<'f, BoneProtections>,
      &mut ConfigIssues,
    ),
  ) -> Option<ArmorConfig> {
    // Only presence is asked here; the reading below reports what it misses.
    let mut ignored: ConfigIssues = ConfigIssues::default();
    let names: ConfigReader<'f, '_> = system
      .read_section(name, &mut ignored)
      .filter(|section| section.has(ArmorConfig::HIT_FRACTION_KEY))?;
    let immunities_name: &str = names.get_text(ArmorConfig::IMMUNITIES_KEY)?.trim();
    let bones_name: Option<&str> = names
      .get_text(ArmorConfig::BONES_KEY)
      .map(str::trim)
      .filter(|bones| !bones.is_empty());
    let item_immunities: Arc<HitImmunities> = Arc::clone(immunities.entry(immunities_name).or_insert_with(|| {
      let read: Option<HitImmunities> = system
        .require_section(immunities_name, issues)
        .map(|mut section| HitImmunities::read(&mut section));

      Arc::new(read.unwrap_or_default())
    }));
    let item_bones: Arc<BoneProtections> = bones_name.map_or_else(Arc::default, |bones_name| {
      Arc::clone(bones.entry(bones_name).or_insert_with(|| {
        let read: Option<BoneProtections> = system
          .require_section(bones_name, issues)
          .map(|mut section| BoneProtections::read(&mut section));

        Arc::new(read.unwrap_or_default())
      }))
    });

    system
      .read_section(name, issues)
      .map(|mut section| ArmorConfig::read(&mut section, (item_bones, item_immunities)))
  }

  /// Returns what outfit or helmet section `section` gives the hits on its wearer; `None` for a section that is
  /// neither.
  pub fn get_armor(&self, section: &str) -> Option<&ArmorConfig> {
    self.armors.get(section)
  }

  /// Returns what creature section `section` gives its hits; `None` for a section that is no living creature's.
  pub fn get(&self, section: &str) -> Option<&CreatureHealthConfig> {
    self.creatures.get(section)
  }

  /// Returns the factors stalkers take hits by for their rank.
  pub fn get_ranks(&self) -> &RankImmunity {
    &self.ranks
  }

  /// Returns how many creature sections were read.
  pub fn count(&self) -> usize {
    self.creatures.len()
  }
}
