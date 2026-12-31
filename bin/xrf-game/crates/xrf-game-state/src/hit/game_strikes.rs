use xrf_error::XrfResult;
use xrf_game_ballistics::{StrikeContext, StrikeTarget, Strikes};
use xrf_game_contract::{Hit, MovementHeading};
use xrf_game_loop::LoopTime;

use crate::body::creature_poser::CreaturePoser;
use crate::hit::game_bullet_targets::GameBulletTargets;
use crate::state::game_state::GameState;

impl GameState {
  /// Returns the hits of the strikes with weapons that landed at the tick of `time`, each on the bone it meets.
  ///
  /// # Errors
  ///
  /// Returns an error when a strike is outside the physics world's range.
  pub(crate) fn find_strike_hits(&self, time: &LoopTime) -> XrfResult<Vec<Hit>> {
    let bodies: GameBulletTargets<'_> = self.lend_bodies();
    let context: StrikeContext<'_> = StrikeContext {
      materials: &self.static_data.bullet_materials,
      physics: &self.level.physics,
      targets: &GameBulletTargets {
        poser: CreaturePoser {
          time: *time,
          ..bodies.poser
        },
        ..bodies
      },
    };
    let mut hits: Vec<Hit> = Vec::new();

    for strike in self.channels.strikes.get() {
      let heading: MovementHeading = MovementHeading::of(strike.aim.direction);

      for StrikeTarget { target, share } in Strikes::find_targets(strike, context)? {
        hits.extend(
          strike
            .hit
            .create(
              strike.striker,
              heading,
              target.object,
              self.static_data.damage_types.get_names(),
            )
            .map(|hit| Hit {
              weapon: Some(strike.weapon),
              bone: self.find_bone_name(target),
              power: hit.power * share,
              impulse: hit.impulse * share,
              ..hit
            }),
        );
      }
    }

    Ok(hits)
  }
}
