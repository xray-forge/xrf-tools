use xrf_game_attributes::AttributeValues;
use xrf_game_contract::{CreatureType, Hit};
use xrf_game_objects::{EntityName, ObjectId, ObjectRecord, ObjectRegistry};

use crate::damage::damage_rule::DamageRule;
use crate::definition::armor_definition::ArmorDefinition;
use crate::definition::defined_creature::DefinedCreature;
use crate::definition::defined_visual::DefinedVisual;
use crate::definition::hit_immunities::HitImmunities;
use crate::equipment::creature_equipment::CreatureEquipment;
use crate::equipment::worn_armor::WornArmor;
use crate::hit::creature_damage_model::CreatureDamageModel;
use crate::hit::creature_harm::CreatureHarm;
use crate::hit::creature_immunities::CreatureImmunities;
use crate::hit::health_overrides::HealthOverrides;
use crate::hit::hit_immunities_source::HitImmunitiesSource;
use crate::hooks::health_hooks::HealthHitModifier;
use crate::system::health::Health;

impl<'a> Health<'a> {
  /// Returns the model that weighs the hits on creature `id` now, or `None` for an object without a creature row or
  /// definition, whose hits are dropped.
  ///
  /// Rank and visual apply to stalkers only, as in X-Ray's `CAI_Stalker`. The worn armour from `equipment` applies
  /// to any creature. The overrides of a creature stand over its own values and its visual's.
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
    let visual: Option<&'a DefinedVisual> = is_stalker
      .then(|| objects.get_visuals().get(id))
      .flatten()
      .and_then(|visual| self.get_configs().get_visual(&visual.name));
    let overrides: HealthOverrides<'a> = self.get_overrides(id);
    let (immunities, source): (&'a HitImmunities, HitImmunitiesSource) =
      match visual.and_then(|visual| visual.immunities.as_deref()) {
        Some(immunities) => (immunities, HitImmunitiesSource::Visual),
        None => (&creature.immunities, HitImmunitiesSource::Creature),
      };

    Some(CreatureDamageModel {
      creature,
      condition: overrides.apply(&creature.health.condition),
      rank_factor: is_stalker.then(|| {
        let rank: Option<i32> = objects.get_traders().get(id).and_then(|trader| trader.rank);

        self.get_configs().get_ranks().get(rank)
      }),
      visual_armor: visual.and_then(|visual| visual.armor.as_deref()),
      armors: equipment
        .list_worn(objects, id)
        .into_iter()
        .filter_map(|item| self.find_worn_armor(item, objects))
        .collect(),
      immunities: CreatureImmunities {
        own: immunities,
        overrides: overrides.immunities,
      },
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

  /// Returns the effect of `hit` on its target by [`CreatureDamageModel::weigh`], after which the `modify` hook changes
  /// the power. `None` for a target without a damage model and for a damage type that no definition declares.
  pub(crate) fn take(
    &self,
    hit: &Hit,
    objects: &ObjectRegistry,
    modify: &HealthHitModifier,
    equipment: &dyn CreatureEquipment,
    values: &AttributeValues<'_>,
  ) -> Option<CreatureHarm> {
    let rule: &DamageRule = self.get_configs().get_rules().get(hit.damage_type)?;

    Some(
      self
        .get_damage_model(hit.target, objects, equipment)?
        .weigh(rule, hit, objects, values, |power| modify(objects, hit, power)),
    )
  }

  /// Returns the effect of `hit` as it would be weighed now, or `None` where one that lands has none.
  ///
  /// Changes nothing. The script's `health.hit` hook is left out, as it is called for hits that land. The effect is the
  /// one on a living creature that is not spared.
  pub fn preview(
    &self,
    hit: &Hit,
    objects: &ObjectRegistry,
    equipment: &dyn CreatureEquipment,
    values: &AttributeValues<'_>,
  ) -> Option<CreatureHarm> {
    self.take(
      hit,
      objects,
      &|_: &ObjectRegistry, _: &Hit, power: f32| power,
      equipment,
      values,
    )
  }

  /// Returns the worn armour of `item` with its condition, or `None` for an item that is no armour.
  fn find_worn_armor(&self, item: ObjectId, objects: &ObjectRegistry) -> Option<WornArmor<'a>> {
    let entity: &EntityName = &objects.get_records().get(item)?.entity;
    let definition: &'a ArmorDefinition = self.get_configs().get_armor(entity)?;

    Some(WornArmor {
      item,
      entity: entity.clone(),
      definition,
      condition: objects.get_items().get(item).map_or(1.0, |row| row.condition),
    })
  }
}
