use xrf_game_attributes::{AttributeId, AttributeValues};
use xrf_game_contract::Hit;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::damage::damage_rule::DamageRule;
use crate::definition::armor_definition::ArmorDefinition;
use crate::definition::armor_rule::ArmorRule;
use crate::definition::bone_hit_scale::BoneHitScale;
use crate::definition::creature_condition::CreatureCondition;
use crate::definition::creature_health_definition::CreatureHealthDefinition;
use crate::definition::defined_creature::DefinedCreature;
use crate::equipment::worn_armor::WornArmor;
use crate::hit::creature_harm::CreatureHarm;
use crate::hit::creature_immunities::CreatureImmunities;
use crate::hit::hit_immunities_source::HitImmunitiesSource;
use crate::hit::hit_item_modifier::HitItemModifier;
use crate::hit::hit_power::HitPower;
use crate::hit::hit_stage::HitStage;
use crate::hit::last_hit::LastHit;

/// Everything that weighs the hits on one creature now, and the last of them.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatureDamageModel<'a> {
  /// Health and immunity definitions of the creature's entity.
  pub creature: &'a DefinedCreature,
  /// Condition in force: that of the creature, with the last chance the game may override.
  pub condition: CreatureCondition,
  /// Rank factor on every hit of a stalker. `None` for a creature without ranks.
  pub rank_factor: Option<f32>,
  /// Armour of a stalker's visual. `None` without any.
  pub visual_armor: Option<&'a ArmorDefinition>,
  /// Worn armour, in the order that a hit meets it.
  pub armors: Vec<WornArmor<'a>>,
  /// Immunities in force: those of a stalker's visual, else those of the creature, with those the game overrides.
  pub immunities: CreatureImmunities<'a>,
  pub immunities_source: HitImmunitiesSource,
  /// Multiplier of every hit after armour and immunity, 1 unless the game overrides it.
  pub damage_taken: f32,
  /// Tick until which a spared creature takes no harm. `None` for one not spared.
  pub spared_until: Option<u64>,
  /// Hit its death would name now. `None` for one not hit since it came online.
  pub last_hit: Option<LastHit>,
}

impl CreatureDamageModel<'_> {
  /// Returns the effect of `hit` on the creature as one of the damage type of `rule` (`CAI_Stalker::Hit`,
  /// `CBaseMonster::Hit`, `CEntityCondition::ConditionHit`). Changes nothing.
  ///
  /// The power is weakened in this order: rank, the visual's armour, hide against a type that plates stop, each
  /// worn armour (`HitOutfitEffect`), protection from modifiers, immunity with the creature's modifiers, and the damage
  /// taken that the game may override. `modify` then changes it. Every stage that changes the power is a step of the
  /// harm.
  ///
  /// The rule of the damage type says what the power left does. The health lost is the power times the condition's
  /// share and, for a type that bones scale, the bone's hit scale. The wound is the power times the bone's wound
  /// scale, and a hit stopped by the hide opens none.
  pub(crate) fn weigh(
    &self,
    rule: &DamageRule,
    hit: &Hit,
    objects: &ObjectRegistry,
    values: AttributeValues<'_>,
    modify: impl FnOnce(f32) -> f32,
  ) -> CreatureHarm {
    let health: &CreatureHealthDefinition = &self.creature.health;
    let bone: Option<&str> = hit.bone.as_deref();
    let mut power: HitPower = HitPower::new(hit.power);
    let mut wear: Vec<(ObjectId, f32)> = Vec::new();
    // A hit that the hide stops opens no wound (`add_wound`).
    let mut is_pierced: bool = true;

    if let Some(factor) = self.rank_factor {
      power.pass(power.left * factor, || HitStage::Rank);
    }

    if let Some(armor) = self.visual_armor {
      let (kept, _) = armor.take(power.left, hit.armor_piercing, rule, bone, 1.0);

      power.pass(kept, || HitStage::VisualArmor);
    }

    if rule.armor == ArmorRule::Plates
      && let Some(skin) = health.skin
    {
      let kept: f32;

      (kept, is_pierced) = skin.take(power.left, hit.armor_piercing);
      power.pass(kept, || HitStage::Hide);
    }

    for armor in &self.armors {
      let (kept, worn) = armor
        .definition
        .take(power.left, hit.armor_piercing, rule, bone, armor.condition);

      power.pass(kept, || HitStage::WornArmor {
        item: armor.item,
        entity: armor.entity.clone(),
      });

      if worn > 0.0 {
        wear.push((armor.item, worn));
      }
    }

    // X-Ray's `ConditionHit` takes off the protection boost first, then applies the immunity less its boost.
    if let Some(protection) = rule.protection {
      power.pass((power.left - values.get_current(protection, 0.0)).max(0.0), || {
        HitStage::Protection {
          items: Self::list_item_modifiers(values, protection, objects),
        }
      });
    }

    let own: f32 = self.immunities.get(&rule.name);
    let immunity: f32 = rule
      .immunity
      .map_or(own, |attribute| values.get_current(attribute, own));

    power.pass(power.left * immunity, || HitStage::Immunity {
      items: rule
        .immunity
        .map(|attribute| Self::list_item_modifiers(values, attribute, objects))
        .unwrap_or_default(),
    });
    power.pass(power.left * self.damage_taken, || HitStage::DamageTaken);
    power.pass(modify(power.left), || HitStage::Script);

    let HitPower { left, steps } = power;
    let scales: BoneHitScale = health.hit_scales.get(bone);
    let scale: f32 = if rule.is_bone_scaled { scales.hit } else { 1.0 };

    CreatureHarm {
      damage_type: rule.id,
      steps,
      power_left: left,
      lost: if rule.takes_health {
        left * health.condition.health_share * scale
      } else {
        0.0
      },
      power_lost: if rule.takes_stamina {
        left * health.condition.stamina_share
      } else {
        0.0
      },
      filled: rule.fills.map(|attribute| (attribute, left)),
      wound: if rule.opens_wound && is_pierced {
        left * scales.wound
      } else {
        0.0
      },
      wear,
    }
  }

  /// Lists the modifiers of worn items on `attribute`, in the order they are summed.
  fn list_item_modifiers(
    values: AttributeValues<'_>,
    attribute: AttributeId,
    objects: &ObjectRegistry,
  ) -> Vec<HitItemModifier> {
    values
      .list_sourced(attribute)
      .into_iter()
      .filter_map(|sourced| {
        Some(HitItemModifier {
          item: sourced.source,
          entity: objects.get_entity(sourced.source)?.clone(),
          modifier: sourced.modifier,
        })
      })
      .collect()
  }
}
