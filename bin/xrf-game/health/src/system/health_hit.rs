use xrf_game_hooks::HookRegistry;
use xrf_game_objects::{ObjectRecord, ObjectRegistry};
use xrf_spawn::AlifeClass;

use crate::config::creature_health_config::CreatureHealthConfig;
use crate::hit::creature_hit::CreatureHit;
use crate::hit::hit_kind::HitKind;
use crate::hooks::health_hooks::HealthHooks;
use crate::system::health::Health;

impl Health {
  /// Returns the health `hit` takes from its target, as `CAI_Stalker::Hit`, `CBaseMonster::Hit` and
  /// `CEntityCondition::ConditionHit` weaken it: a stalker's rank, a monster's hide against a bullet, the immunity to
  /// its kind, the hit hook, then the condition's share and the struck bone's scale. `None` for a target with no
  /// creature row or no creature section.
  pub(crate) fn take(&self, hit: &CreatureHit, (objects, hooks): (&ObjectRegistry, &HookRegistry)) -> Option<f32> {
    objects.get_creatures().get(hit.target)?;

    let record: &ObjectRecord = objects.get_records().get(hit.target)?;
    let config: &CreatureHealthConfig = self.get_configs().get(&record.section)?;
    let kind: HitKind = hit.kind.get_taken();
    let mut power: f32 = hit.power;

    if AlifeClass::from_cls_id(&record.class) == AlifeClass::SeStalker {
      let rank: Option<i32> = objects.get_traders().get(hit.target).and_then(|trader| trader.rank);

      power *= self.get_configs().get_ranks().get(rank);
    }

    if let (Some(skin), HitKind::FireWound) = (config.skin, kind) {
      (power, _) = skin.take((power, hit.armor_piercing));
    }

    power *= config.immunities.get(kind);
    power = hooks
      .get(&HealthHooks::HIT)
      .map_or(power, |modify| modify(objects, hit, power));

    if !kind.is_harming() {
      return Some(0.0);
    }

    let scale: f32 = if kind.is_bone_scaled() {
      config.hit_scales.get(hit.bone.as_deref()).hit
    } else {
      1.0
    };

    Some(power * config.condition.health_hit_part * scale)
  }
}
