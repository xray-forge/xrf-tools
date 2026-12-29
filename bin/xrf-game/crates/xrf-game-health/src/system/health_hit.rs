use xrf_game_attributes::{AttributeId, AttributeValues};
use xrf_game_contract::{CreatureType, Hit, HitKind};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};

use crate::config::creature_visual_config::CreatureVisualConfig;
use crate::definition::armor_definition::ArmorDefinition;
use crate::definition::bone_hit_scale::BoneHitScale;
use crate::definition::creature_health_definition::CreatureHealthDefinition;
use crate::definition::defined_creature::DefinedCreature;
use crate::definition::hit_immunities::HitImmunities;
use crate::equipment::creature_equipment::CreatureEquipment;
use crate::equipment::worn_armor::WornArmor;
use crate::hit::creature_damage_model::CreatureDamageModel;
use crate::hit::creature_harm::CreatureHarm;
use crate::hit::health_overrides::HealthOverrides;
use crate::hit::hit_immunities_source::HitImmunitiesSource;
use crate::hooks::health_hooks::HealthHitModifier;
use crate::system::health::Health;

impl<'a> Health<'a> {
  /// Returns the model that weighs the hits on creature `id` now, or `None` for an object without a creature row or
  /// definition, whose hits are dropped.
  ///
  /// Rank and visual apply to stalkers only, as in X-Ray's `CAI_Stalker`. The outfit and helmet from `equipment`
  /// apply to any creature that wears one. The overrides of a creature stand over its own values and its visual's.
  pub fn get_damage_model(
    &self,
    id: ObjectId,
    objects: &ObjectRegistry,
    equipment: &dyn CreatureEquipment,
  ) -> Option<CreatureDamageModel<'a>> {
    objects.get_creatures().get(id)?;

    let record: &ObjectRecord = objects.get_records().get(id)?;
    let creature: &'a DefinedCreature = self.get_configs().get(&record.entity)?;
    let is_stalker: bool = creature.r#type == CreatureType::Stalker;
    let visual: Option<&'a CreatureVisualConfig> = is_stalker
      .then(|| objects.get_visuals().get(id))
      .flatten()
      .and_then(|visual| self.get_visuals().get(&visual.name));
    let overrides: HealthOverrides = self.get_overrides(id);
    let (immunities, source): (HitImmunities, HitImmunitiesSource) =
      match visual.and_then(|visual| visual.immunities.as_deref()) {
        Some(immunities) => (*immunities, HitImmunitiesSource::Visual),
        None => (*creature.immunities, HitImmunitiesSource::Creature),
      };

    Some(CreatureDamageModel {
      creature,
      condition: overrides.apply(&creature.health.condition),
      rank_factor: is_stalker.then(|| {
        let rank: Option<i32> = objects.get_traders().get(id).and_then(|trader| trader.rank);

        self.get_configs().get_ranks().get(rank)
      }),
      protections: visual.and_then(|visual| visual.protections.as_deref()),
      armors: [
        (equipment.get_outfit(objects, id), false),
        (equipment.get_helmet(objects, id), true),
      ]
      .into_iter()
      .filter_map(|(item, is_helmet)| self.find_worn_armor(item?, is_helmet, objects))
      .collect(),
      immunities: overrides.immunities.apply(&immunities),
      immunities_source: if overrides.immunities.is_empty() {
        source
      } else {
        HitImmunitiesSource::Overrides
      },
      damage_taken: overrides.damage_taken,
      spared_until: self.get_spared_until(id),
      last_hit: self.get_last_hit(id),
    })
  }

  /// Returns the effect of `hit` on its target, or `None` for a target without a damage model (`CAI_Stalker::Hit`,
  /// `CBaseMonster::Hit`, `CEntityCondition::ConditionHit`).
  ///
  /// The power is weakened in this order: rank, bone armour or hide against a bullet, outfit, helmet
  /// (`HitOutfitEffect`), immunity with the creature's modifiers, and the damage taken that the game may override. The
  /// `modify` hook then changes it.
  ///
  /// A radiation hit loses the radiation protection from modifiers before the immunity applies, and gives only
  /// radiation. For any other hit the health lost is the power times the condition's share and the bone's hit scale.
  /// The wound is the power times the bone's wound scale, and a bullet stopped by the hide opens none.
  pub(crate) fn take(
    &self,
    hit: &Hit,
    objects: &ObjectRegistry,
    modify: &HealthHitModifier,
    equipment: &dyn CreatureEquipment,
    values: AttributeValues<'_>,
  ) -> Option<CreatureHarm> {
    let model: CreatureDamageModel<'_> = self.get_damage_model(hit.target, objects, equipment)?;
    let health: &CreatureHealthDefinition = &model.creature.health;
    let kind: HitKind = hit.kind.get_taken();
    let mut power: f32 = hit.power;
    let mut wear: Vec<(ObjectId, f32)> = Vec::new();
    // A bullet that the hide stops opens no wound (`add_wound`).
    let mut is_pierced: bool = true;

    if let Some(factor) = model.rank_factor {
      power *= factor;
    }

    if kind == HitKind::FireWound {
      if let Some(protections) = model.protections {
        power = protections.take(power, hit.armor_piercing, hit.bone.as_deref());
      }

      if let Some(skin) = health.skin {
        (power, is_pierced) = skin.take(power, hit.armor_piercing);
      }
    }

    for armor in &model.armors {
      let worn: f32;

      (power, worn) = armor
        .definition
        .take(power, hit.armor_piercing, kind, hit.bone.as_deref(), armor.condition);

      if worn > 0.0 {
        wear.push((armor.item, worn));
      }
    }

    // X-Ray's `ConditionHit` takes off the radiation protection boost first, then applies the immunity less its boost.
    if kind == HitKind::Radiation {
      power = (power - values.get_current(AttributeId::PROTECTION_RADIATION, 0.0)).max(0.0);
    }

    power *= values.get_current(Self::get_immunity(kind), model.immunities.get(kind));
    power *= model.damage_taken;
    power = modify(objects, hit, power);

    let scales: BoneHitScale = health.hit_scales.get(hit.bone.as_deref());
    let scale: f32 = if kind.is_bone_scaled() { scales.hit } else { 1.0 };

    Some(CreatureHarm {
      lost: if kind.is_harming() {
        power * health.condition.health_share * scale
      } else {
        0.0
      },
      radiation: if kind == HitKind::Radiation { power } else { 0.0 },
      // Radiation takes no stamina, just as it takes no health.
      power_lost: if kind.is_harming() {
        power * health.condition.stamina_share
      } else {
        0.0
      },
      wound: if kind.is_wounding() && is_pierced {
        power * scales.wound
      } else {
        0.0
      },
      wear,
    })
  }

  /// Returns the attribute whose modifiers change the configured immunity to `kind`.
  pub(crate) fn get_immunity(kind: HitKind) -> AttributeId {
    match kind {
      HitKind::Burn | HitKind::LightBurn => AttributeId::IMMUNITY_BURN,
      HitKind::Shock => AttributeId::IMMUNITY_SHOCK,
      HitKind::ChemicalBurn => AttributeId::IMMUNITY_CHEMICAL_BURN,
      HitKind::Radiation => AttributeId::IMMUNITY_RADIATION,
      HitKind::Telepatic => AttributeId::IMMUNITY_TELEPATIC,
      HitKind::Wound | HitKind::Wound2 => AttributeId::IMMUNITY_WOUND,
      HitKind::FireWound => AttributeId::IMMUNITY_FIRE_WOUND,
      HitKind::Strike => AttributeId::IMMUNITY_STRIKE,
      HitKind::Explosion => AttributeId::IMMUNITY_EXPLOSION,
    }
  }

  /// Returns the worn armour of `item` with its condition, or `None` for an item that is no armour. `is_helmet` marks
  /// the helmet slot.
  fn find_worn_armor(&self, item: ObjectId, is_helmet: bool, objects: &ObjectRegistry) -> Option<WornArmor<'a>> {
    let definition: &'a ArmorDefinition = self.get_configs().get_armor(&objects.get_records().get(item)?.entity)?;

    Some(WornArmor {
      item,
      is_helmet,
      definition,
      condition: objects.get_items().get(item).map_or(1.0, |row| row.condition),
    })
  }
}
