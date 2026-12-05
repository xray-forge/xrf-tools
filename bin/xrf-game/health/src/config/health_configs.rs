use std::collections::HashMap;
use std::sync::Arc;

use xrf_game_config::{ConfigFile, ConfigIssues};

use crate::config::bone_hit_scales::BoneHitScales;
use crate::config::creature_condition::CreatureCondition;
use crate::config::creature_health_config::CreatureHealthConfig;
use crate::config::creature_section::CreatureSection;
use crate::config::hit_immunities::HitImmunities;
use crate::config::rank_immunity::RankImmunity;
use crate::config::skin_armor::SkinArmor;

/// What every creature section of a tree gives its hits, read once at a new game, and the factor stalkers take hits by
/// for their rank.
#[derive(Debug, Default)]
pub struct HealthConfigs {
  creatures: HashMap<String, CreatureHealthConfig>,
  ranks: RankImmunity,
}

impl HealthConfigs {
  /// The key only a living creature's condition section holds.
  const HEALTH_HIT_PART_KEY: &'static str = "health_hit_part";

  /// Reads every living creature's section of `system`: one naming an `immunities_sect` whose condition section holds
  /// the `health_hit_part` `CEntityCondition::LoadCondition` requires. Missing keys are counted at info level and listed
  /// at debug.
  pub fn read(system: &ConfigFile) -> Self {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let ranks: RankImmunity = system
      .require_section(RankImmunity::SECTION, &mut issues)
      .map(|mut section| RankImmunity::read(&mut section))
      .unwrap_or_default();
    let mut immunities: HashMap<&str, Arc<HitImmunities>> = HashMap::new();
    let mut hit_scales: HashMap<&str, Arc<BoneHitScales>> = HashMap::new();
    let mut creatures: HashMap<String, CreatureHealthConfig> = HashMap::new();

    for name in system.get_section_names() {
      let Some(parts) = CreatureSection::find(system, name) else {
        continue;
      };
      let Some(condition) = system
        .read_section(parts.condition, &mut issues)
        .filter(|section| section.has(Self::HEALTH_HIT_PART_KEY))
        .map(|mut section| CreatureCondition::read(&mut section))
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
      "Health: {} creature sections, {} keys missing, listed at debug level",
      creatures.len(),
      issues.len()
    );

    for issue in &issues {
      log::debug!("Health config: {issue}");
    }

    Self { creatures, ranks }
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
