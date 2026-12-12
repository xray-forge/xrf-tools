use std::time::Duration;

use xrf_game_attributes::{AttributeId, AttributeModifier, AttributeRegistry, ModifierOperation};
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};
use xrf_spawn::ClsId;

use crate::definition::attribute_change::AttributeChange;
use crate::definition::effect_definition::EffectDefinition;
use crate::definition::effect_definitions::EffectDefinitions;
use crate::definition::effect_duration::EffectDuration;
use crate::definition::effect_stacking::EffectStacking;
use crate::definition::stack_policy::StackPolicy;

impl EffectDefinitions {
  /// X-Ray's boosters (`ef_boosters_section_names`), each read as `SBooster::Load` reads its kind.
  const BOOSTERS: [&'static str; 17] = [
    "boost_health_restore",
    "boost_power_restore",
    "boost_radiation_restore",
    "boost_bleeding_restore",
    "boost_max_weight",
    "boost_radiation_protection",
    "boost_telepat_protection",
    "boost_chemburn_protection",
    "boost_burn_immunity",
    "boost_shock_immunity",
    "boost_radiation_immunity",
    "boost_telepat_immunity",
    "boost_chemburn_immunity",
    "boost_explosion_immunity",
    "boost_strike_immunity",
    "boost_fire_wound_immunity",
    "boost_wound_immunity",
  ];

  /// Reads the effects of every eatable item section of `system` (class `S_FOOD`, which X-Ray's `II_FOOD`, `II_MEDKI`,
  /// `II_ANTIR` and `II_BOTTL` items all are), as `CEatableItem::UseBy` applies them: an instant effect of the
  /// section's `eat_*` changes (`SMedicineInfluenceValues`), then one lasting effect per booster whose value is above
  /// 0 (`CActorCondition::ApplyBooster`), each in its booster's stack group, replacing a booster of its kind from any
  /// source. What the game does not model is logged once per key at debug level; a definition `registry` refuses is
  /// left out with a warning, as the adapter should make none.
  pub fn read(system: &ConfigFile, registry: &AttributeRegistry) -> Self {
    let mut definitions: Self = Self::default();
    let mut issues: ConfigIssues = ConfigIssues::default();
    let mut items: usize = 0;

    for name in system.get_section_names() {
      let Some(mut section): Option<ConfigReader<'_, '_>> = system.read_section(name, &mut issues) else {
        continue;
      };
      let is_eatable: bool = section
        .get_text("class")
        .and_then(|class| ClsId::from_class_name(class.trim()))
        .is_some_and(|class| class == ClsId::SFood);

      if !is_eatable {
        continue;
      }

      let read: Vec<EffectDefinition> = Self::read_item(&mut section);

      for refusal in definitions.add_item(name, read, registry) {
        log::warn!("Effect config: {refusal}");
      }

      if !definitions.get_item(name).is_empty() {
        items += 1;
      }
    }

    log::info!(
      "Effects: {} effects of {items} eatable items, {} keys not modelled, listed at debug level",
      definitions.len(),
      issues.len()
    );

    for issue in &issues {
      log::debug!("Effect config: {issue}");
    }

    definitions
  }

  /// Returns the effects an item of `section` applies: its instant changes, then its boosters.
  pub(crate) fn read_item(section: &mut ConfigReader<'_, '_>) -> Vec<EffectDefinition> {
    let name: String = String::from(section.get_name());
    let mut read: Vec<EffectDefinition> = Vec::new();
    let changes: Vec<AttributeChange> = Self::read_changes(section);

    if !changes.is_empty() {
      read.push(EffectDefinition {
        key: name.clone(),
        duration: EffectDuration::Instant,
        changes,
        modifiers: Vec::new(),
        // An instant effect never stays on, so it stands in for nothing.
        stacking: EffectStacking {
          group: name.clone(),
          policy: StackPolicy::Replace,
        },
      });
    }

    let time: f32 = section.read_or("boost_time", 0.0_f32);

    for key in Self::BOOSTERS {
      let value: f32 = section.read_or(key, 0.0_f32);

      if value <= 0.0 {
        continue;
      }

      let Some(modifier) = Self::get_booster_modifier(key, value) else {
        continue;
      };

      read.push(EffectDefinition {
        key: format!("{name}:{key}"),
        duration: EffectDuration::HasDuration(Duration::from_secs_f32(time.max(0.0))),
        changes: Vec::new(),
        modifiers: vec![modifier],
        stacking: EffectStacking {
          group: String::from(key),
          policy: StackPolicy::Replace,
        },
      });
    }

    read
  }

  /// Returns the instant changes of `section`'s `eat_*` keys and `wounds_heal_perc`, X-Ray's `ApplyInfluence`, those
  /// of 0 left out.
  fn read_changes(section: &mut ConfigReader<'_, '_>) -> Vec<AttributeChange> {
    if section.read_or("eat_max_power", 0.0_f32) != 0.0 {
      section.push_key("eat_max_power", "stamina has no maximum to raise yet");
    }

    if section.read_or("apply_time_sec", -1.0_f32) >= 0.0 {
      section.push_key(
        "apply_time_sec",
        "changes spread over time are not modelled: they apply at once",
      );
    }

    let read: [AttributeChange; 6] = [
      AttributeChange {
        attribute: AttributeId::HEALTH,
        amount: section.read_or("eat_health", 0.0),
      },
      AttributeChange {
        attribute: AttributeId::POWER,
        amount: section.read_or("eat_power", 0.0),
      },
      AttributeChange {
        attribute: AttributeId::SATIETY,
        amount: section.read_or("eat_satiety", 0.0),
      },
      AttributeChange {
        attribute: AttributeId::RADIATION,
        amount: section.read_or("eat_radiation", 0.0),
      },
      AttributeChange {
        attribute: AttributeId::WOUNDS,
        amount: section.read_or("wounds_heal_perc", 0.0_f32).clamp(0.0, 1.0),
      },
      AttributeChange {
        attribute: AttributeId::ALCOHOL,
        amount: section.read_or("eat_alcohol", 0.0),
      },
    ];

    read.into_iter().filter(|change| change.amount != 0.0).collect()
  }

  /// Returns the modifier booster `key` of `value` puts on, as `CActorCondition::BoostParameters` adds it: the rates
  /// and the carry weight raised, each immunity lowered (`GetHitImmunity() - m_fBoost*Immunity`), each protection
  /// raised.
  fn get_booster_modifier(key: &str, value: f32) -> Option<AttributeModifier> {
    let (attribute, magnitude): (AttributeId, f32) = match key {
      "boost_health_restore" => (AttributeId::HEALTH_RESTORE, value),
      "boost_power_restore" => (AttributeId::POWER_RESTORE, value),
      "boost_radiation_restore" => (AttributeId::RADIATION_DECAY, value),
      "boost_bleeding_restore" => (AttributeId::WOUNDS_HEALING, value),
      "boost_max_weight" => (AttributeId::CARRY_WEIGHT, value),
      "boost_radiation_protection" => (AttributeId::PROTECTION_RADIATION, value),
      "boost_telepat_protection" => (AttributeId::PROTECTION_TELEPATIC, value),
      "boost_chemburn_protection" => (AttributeId::PROTECTION_CHEMICAL_BURN, value),
      "boost_burn_immunity" => (AttributeId::IMMUNITY_BURN, -value),
      "boost_shock_immunity" => (AttributeId::IMMUNITY_SHOCK, -value),
      "boost_radiation_immunity" => (AttributeId::IMMUNITY_RADIATION, -value),
      "boost_telepat_immunity" => (AttributeId::IMMUNITY_TELEPATIC, -value),
      "boost_chemburn_immunity" => (AttributeId::IMMUNITY_CHEMICAL_BURN, -value),
      "boost_explosion_immunity" => (AttributeId::IMMUNITY_EXPLOSION, -value),
      "boost_strike_immunity" => (AttributeId::IMMUNITY_STRIKE, -value),
      "boost_fire_wound_immunity" => (AttributeId::IMMUNITY_FIRE_WOUND, -value),
      "boost_wound_immunity" => (AttributeId::IMMUNITY_WOUND, -value),
      _ => return None,
    };

    Some(AttributeModifier {
      attribute,
      operation: ModifierOperation::Add,
      magnitude,
    })
  }
}
