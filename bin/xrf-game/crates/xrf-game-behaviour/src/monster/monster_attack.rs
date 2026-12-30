use xrf_error::XrfResult;
use xrf_game_contract::{DamageTypes, Hit, MovementHeading};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectPlace};
use xrf_math::glam::Vec3;

use crate::attack::attack_order::AttackOrder;
use crate::monster::attack_bodies::AttackBodies;
use crate::monster::attack_gait::AttackGait;
use crate::monster::attack_jump::AttackJump;
use crate::monster::creature_attack_definition::CreatureAttackDefinition;
use crate::monster::monster_jump::MonsterJump;
use crate::monster::monster_strike::MonsterStrike;
use crate::monster::strike_hit::StrikeHit;

/// Monster at one tick of its attack, with its definition, its facing and its target's place.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MonsterAttack<'a> {
  definition: &'a CreatureAttackDefinition,
  attacker: ObjectId,
  target: ObjectId,
  heading: MovementHeading,
  /// Offset in metres from its feet to its target's.
  offset: Vec3,
  /// Position of its target's feet.
  goal: Vec3,
}

impl<'a> MonsterAttack<'a> {
  /// Height above the target's feet that a leap aims at, in metres, about that of the root bone X-Ray aims at.
  const LEAP_HEIGHT: f32 = 0.9;

  /// Creates the attack of `attacker`, standing at `place`, on `target`, standing at `goal`.
  pub(crate) fn new(
    definition: &'a CreatureAttackDefinition,
    attacker: ObjectId,
    place: ObjectPlace,
    target: ObjectId,
    goal: Vec3,
  ) -> Self {
    Self {
      definition,
      attacker,
      target,
      heading: MovementHeading::of_angles(place.direction),
      offset: goal - place.position,
      goal,
    }
  }

  /// Returns the hit landed at the tick of `time` by a body in the state `gait`, if any.
  ///
  /// In the air it strikes once a leap, as it passes its target. On the ground it strikes once a period, with the first
  /// strike for its gait that reaches; the search starts one strike later each period.
  pub(crate) fn find_hit(
    &self,
    time: &LoopTime,
    order: &AttackOrder,
    gait: AttackGait,
    damage_types: &DamageTypes,
  ) -> Option<Hit> {
    let hit: &StrikeHit = match gait {
      AttackGait::Helpless => return None,
      AttackGait::InAir => {
        let jump: &MonsterJump = self.definition.jump.as_ref()?;

        order
          .jump
          .filter(|made| !made.is_over && jump.get_reach().covers(self.heading, self.offset))
          .map(|_| &jump.hit)?
      }
      AttackGait::Standing | AttackGait::Running => {
        let turn: usize = order.find_turn(time.tick)?;
        let strikes: &[MonsterStrike] = &self.definition.strikes;

        (0..strikes.len())
          .map(|next| &strikes[(turn + next) % strikes.len()])
          .find(|strike| {
            strike.is_running == (gait == AttackGait::Running) && strike.reach.covers(self.heading, self.offset)
          })
          .map(|strike| &strike.hit)?
      }
    };

    hit.create(self.attacker, self.heading, self.target, damage_types)
  }

  /// Returns the change of velocity for a leap at the target at the tick of `time`, or `None` when it does not leap.
  ///
  /// It leaps at most once a period, after the definition's delay since its last leap, from a place the definition
  /// allows and with a free way to the target.
  ///
  /// # Errors
  ///
  /// Returns an error when a place is outside the physics world's range.
  pub(crate) fn find_leap(
    &self,
    time: &LoopTime,
    order: &AttackOrder,
    bodies: &dyn AttackBodies,
  ) -> XrfResult<Option<Vec3>> {
    let Some(jump) = self.definition.jump.as_ref().filter(|jump| {
      order.find_turn(time.tick).is_some()
        && Self::is_rested(time, order.jump, jump)
        && jump.can_reach(self.heading, self.offset)
    }) else {
      return Ok(None);
    };

    bodies.find_jump(
      self.attacker,
      self.goal + Vec3::Y * Self::LEAP_HEIGHT,
      jump.speed_factor,
    )
  }

  /// Returns whether the delay of `jump` has passed since the `last` leap.
  fn is_rested(time: &LoopTime, last: Option<AttackJump>, jump: &MonsterJump) -> bool {
    last.is_none_or(|last| {
      u128::from(time.tick.saturating_sub(last.tick)) * time.step.as_nanos() >= jump.get_delay().as_nanos()
    })
  }
}
