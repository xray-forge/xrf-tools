use xrf_game_combat::{Hit, HitKind};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_spawn::AlifeClass;

use crate::config::armor_config::ArmorConfig;
use crate::config::bone_hit_scale::BoneHitScale;
use crate::config::creature_health_config::CreatureHealthConfig;
use crate::config::creature_visual_config::CreatureVisualConfig;
use crate::config::hit_immunities::HitImmunities;
use crate::equipment::creature_equipment::CreatureEquipment;
use crate::equipment::worn_armor::WornArmor;
use crate::hit::creature_damage_model::CreatureDamageModel;
use crate::hit::creature_harm::CreatureHarm;
use crate::hooks::health_hooks::HealthHitModifier;
use crate::system::health::Health;

impl<'a> Health<'a> {
  /// Returns what weighs creature `id`'s hits now: rank and the visual its visual row names weigh stalker classes only,
  /// as only `CAI_Stalker` reads them; the outfit and helmet its `equipment` names weigh any creature wearing one.
  /// `None` for an object with no creature row or no creature section, whose hits are dropped.
  pub fn get_damage_model(
    &self,
    id: ObjectId,
    (objects, equipment): (&ObjectRegistry, &dyn CreatureEquipment),
  ) -> Option<CreatureDamageModel<'a>> {
    objects.get_creatures().get(id)?;

    let record: &ObjectRecord = objects.get_records().get(id)?;
    let config: &'a CreatureHealthConfig = self.get_configs().get(&record.section)?;
    let is_stalker: bool = AlifeClass::from_cls_id(&record.class) == AlifeClass::SeStalker;
    let visual: Option<&'a CreatureVisualConfig> = is_stalker
      .then(|| objects.get_visuals().get(id))
      .flatten()
      .and_then(|visual| self.get_visuals().get(&visual.name));
    let visual_immunities: Option<&'a HitImmunities> = visual.and_then(|visual| visual.immunities.as_deref());

    Some(CreatureDamageModel {
      config,
      rank_factor: is_stalker.then(|| {
        let rank: Option<i32> = objects.get_traders().get(id).and_then(|trader| trader.rank);

        self.get_configs().get_ranks().get(rank)
      }),
      protections: visual.and_then(|visual| visual.protections.as_deref()),
      armors: [equipment.get_outfit(objects, id), equipment.get_helmet(objects, id)]
        .into_iter()
        .flatten()
        .filter_map(|item| self.find_worn_armor(item, objects))
        .collect(),
      immunities: visual_immunities.unwrap_or(&config.immunities),
      is_visual_immunities: visual_immunities.is_some(),
      spared_until: self.get_spared_until(id),
    })
  }

  /// Returns what `hit` does to its target, as `CAI_Stalker::Hit`, `CBaseMonster::Hit` and
  /// `CEntityCondition::ConditionHit` weaken it by its damage model: a stalker's rank and its visual's bone armour
  /// against a bullet, a monster's hide against one, the outfit then the helmet worn (`HitOutfitEffect`), the immunity
  /// in force and the `modify` hook give its power; the health it takes is that by the condition's share and the
  /// struck bone's hit scale, the wound it opens that by the bone's wound scale, none when the hide stopped the bullet.
  /// `None` for a target without a damage model.
  pub(crate) fn take(
    &self,
    hit: &Hit,
    (objects, modify, equipment): (&ObjectRegistry, &HealthHitModifier, &dyn CreatureEquipment),
  ) -> Option<CreatureHarm> {
    let model: CreatureDamageModel<'_> = self.get_damage_model(hit.target, (objects, equipment))?;
    let config: &CreatureHealthConfig = model.config;
    let kind: HitKind = hit.kind.get_taken();
    let mut power: f32 = hit.power;
    let mut wear: Vec<(ObjectId, f32)> = Vec::new();
    // A bullet the hide stops opens no wound (`add_wound`).
    let mut is_pierced: bool = true;

    if let Some(factor) = model.rank_factor {
      power *= factor;
    }

    if kind == HitKind::FireWound {
      if let Some(protections) = model.protections {
        power = protections.take((power, hit.armor_piercing), hit.bone.as_deref());
      }

      if let Some(skin) = config.skin {
        (power, is_pierced) = skin.take((power, hit.armor_piercing));
      }
    }

    for armor in &model.armors {
      let worn: f32;

      (power, worn) = armor.config.take(
        (power, hit.armor_piercing),
        (kind, hit.bone.as_deref()),
        armor.condition,
      );

      if worn > 0.0 {
        wear.push((armor.item, worn));
      }
    }

    power *= model.immunities.get(kind);
    power = modify(objects, hit, power);

    let scales: BoneHitScale = config.hit_scales.get(hit.bone.as_deref());
    let scale: f32 = if kind.is_bone_scaled() { scales.hit } else { 1.0 };

    Some(CreatureHarm {
      lost: if kind.is_harming() {
        power * config.condition.health_hit_part * scale
      } else {
        0.0
      },
      // Radiation leaves before the power part, as it leaves health alone.
      power_lost: if kind.is_harming() {
        power * config.condition.power_hit_part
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

  /// Returns `item` as worn armour: its section's outfit or helmet config and its condition; `None` for an item whose
  /// section is neither, which protects from nothing.
  fn find_worn_armor(&self, item: ObjectId, objects: &ObjectRegistry) -> Option<WornArmor<'a>> {
    let config: &'a ArmorConfig = self
      .get_configs()
      .get_armor(&objects.get_records().get(item)?.section)?;

    Some(WornArmor {
      item,
      config,
      condition: objects.get_items().get(item).map_or(1.0, |row| row.condition),
    })
  }
}
