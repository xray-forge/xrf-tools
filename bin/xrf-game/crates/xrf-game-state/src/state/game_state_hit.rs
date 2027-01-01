use std::borrow::Cow;

use xrf_collections::OrderedMap;
use xrf_game_ballistics::{BulletHit, BulletSource, BulletTarget};
use xrf_game_body::CreatureBody;
use xrf_game_collision::CreatureShape;
use xrf_game_contract::{DamageTypeId, DamageTypeKind, Hit, HitRequest};
use xrf_game_definition::DefinitionReference;
use xrf_game_movement::MovementCrash;
use xrf_game_objects::ObjectId;
use xrf_game_weapons::AmmoDefinition;
use xrf_math::glam::Vec3;

use crate::state::game_state::GameState;

impl GameState {
  /// Takes the hits that creatures were asked to take, by creature in id order.
  pub(crate) fn take_asked_hits(&mut self, tick: u64) -> Vec<Hit> {
    let asked: OrderedMap<ObjectId, Vec<HitRequest>> = self.world.stores.take_requests(tick, |row| {
      (!row.hits.is_empty()).then(|| std::mem::take(&mut row.hits))
    });

    asked
      .into_iter()
      .flat_map(|(target, requests)| requests.into_iter().map(move |request| (target, request)))
      .map(|(target, request)| Hit {
        target,
        owner: request.owner,
        weapon: None,
        bone: request.bone,
        damage_type: request.damage_type,
        power: request.power,
        armor_piercing: request.armor_piercing,
        direction: Vec3::ZERO,
        impulse: 0.0,
      })
      .collect()
  }

  /// Returns the hit of a bullet on a body (`CBulletManager::DynamicObjectHit`), of its round's damage type and with
  /// the bone named by the creature's skeleton; `None` for a level face and a round without a type.
  pub(crate) fn find_creature_hit(&self, hit: &BulletHit) -> Option<Hit> {
    let target: BulletTarget = hit.target?;
    let ammo: Cow<'_, AmmoDefinition>;
    let damage_type: &DefinitionReference<DamageTypeKind> = match &hit.source {
      BulletSource::Round { ammo: entity, .. } => {
        ammo = self.static_data.weapons.get_ammo(entity);
        ammo.damage_type.as_ref()?
      }
      BulletSource::Fragment { entity } => &self.static_data.explosions.get(entity)?.fragments.as_ref()?.damage_type,
    };

    Some(Hit {
      target: target.object,
      owner: hit.owner,
      weapon: hit.source.get_weapon(),
      bone: self.find_bone_name(target),
      damage_type: self.find_damage_type(damage_type)?,
      power: hit.power,
      armor_piercing: hit.armor_piercing,
      direction: hit.direction,
      impulse: hit.impulse,
    })
  }

  /// Returns the name of the bone of `target` in its creature's skeleton.
  pub(crate) fn find_bone_name(&self, target: BulletTarget) -> Option<String> {
    let body: &CreatureBody = self.world.stores.bodies.get(target.object)?;

    body.model.get_bone_name(usize::from(target.bone)).map(String::from)
  }

  /// Returns the hit of a crash on `mover` itself, as the collision `SHit` in `CActor::UpdateCL`, without bone, weapon
  /// or armour piercing. Its damage type is the one that the mover's body names for the ground; `None` without one.
  pub(crate) fn find_crash_hit(&self, mover: ObjectId, crash: MovementCrash) -> Option<Hit> {
    let shape: &CreatureShape = self
      .static_data
      .creature_shapes
      .find(self.world.objects.get_entity(mover)?)?;
    let damage_type: &DefinitionReference<DamageTypeKind> = if crash.is_injurious {
      shape.injurious_crash_damage_type.as_ref()?
    } else {
      shape.crash_damage_type.as_ref()?
    };

    Some(Hit {
      target: mover,
      owner: mover,
      weapon: None,
      bone: None,
      damage_type: self.find_damage_type(damage_type)?,
      power: crash.power,
      armor_piercing: 0.0,
      direction: Vec3::ZERO,
      impulse: 0.0,
    })
  }

  /// Returns the damage type that a definition refers to. A load refuses a reference to an undeclared one.
  fn find_damage_type(&self, reference: &DefinitionReference<DamageTypeKind>) -> Option<DamageTypeId> {
    self.static_data.damage_types.get_names().find(reference.get_name())
  }
}
