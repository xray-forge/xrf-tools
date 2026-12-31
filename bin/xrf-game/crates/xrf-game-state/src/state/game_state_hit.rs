use xrf_collections::OrderedMap;
use xrf_game_body::CreatureBody;
use xrf_game_contract::{DamageTypeId, Hit, HitRequest};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::state::game_hit_command::GameHitCommand;
use crate::state::game_hit_error::GameHitError;
use crate::state::game_state::GameState;

impl GameState {
  /// Asks the creature of `command` to take its hit at the next tick.
  ///
  /// # Errors
  ///
  /// Returns an error, asking nothing, for a creature that is dead, offline or takes no hits, an attacker that does not
  /// exist, an unknown damage type or bone, and a power or piercing that no hit has.
  pub(crate) fn hit(&mut self, command: GameHitCommand) -> Result<(), GameHitError> {
    let GameHitCommand {
      creature,
      damage_type,
      power,
      armor_piercing,
      bone,
      attacker,
    } = command;
    let target: ObjectId = ObjectId::of_raw(creature)
      .filter(|id| self.world.objects.is_online(*id) && self.world.objects.is_alive(*id))
      .filter(|id| self.get_damage_model(*id).is_some())
      .ok_or(GameHitError::NoCreature { creature })?;
    let owner: ObjectId = match attacker {
      Some(attacker) => ObjectId::of_raw(attacker)
        .filter(|id| self.world.objects.get_records().contains(*id))
        .ok_or(GameHitError::NoAttacker { attacker })?,
      None => target,
    };

    if !(power.is_finite() && power > 0.0 && armor_piercing.is_finite() && armor_piercing >= 0.0) {
      return Err(GameHitError::BadStrength { power, armor_piercing });
    }

    let damage_type: DamageTypeId = self
      .static_data
      .damage_types
      .get_names()
      .find(&damage_type)
      .ok_or(GameHitError::NoDamageType { damage_type })?;

    let bone: Option<String> = bone
      .map(|bone| self.find_bone(target, &bone).map(String::from))
      .transpose()?;

    let tick: u64 = self.progress.time.get_tick();

    self
      .world
      .stores
      .requests
      .get_mut_or_default(target, tick)
      .hits
      .push(HitRequest {
        owner,
        damage_type,
        power,
        armor_piercing,
        bone,
      });

    Ok(())
  }

  /// Returns the name of the bone `bone`, in any case, as the body of `creature` has it. Wounds tell bones apart by it.
  ///
  /// # Errors
  ///
  /// Returns an error for a creature without a body now, and for a bone that its body lacks.
  pub fn find_bone(&self, creature: ObjectId, bone: &str) -> Result<&str, GameHitError> {
    let body: &CreatureBody = self.world.stores.bodies.get(creature).ok_or(GameHitError::NoBody {
      creature: creature.get_raw(),
    })?;

    (0..)
      .map_while(|index| body.model.get_bone_name(index))
      .find(|name| name.eq_ignore_ascii_case(bone))
      .ok_or_else(|| GameHitError::NoBone {
        creature: creature.get_raw(),
        bone: String::from(bone),
      })
  }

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
}
