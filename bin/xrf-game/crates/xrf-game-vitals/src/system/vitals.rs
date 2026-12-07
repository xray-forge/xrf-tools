use xrf_game_world::RowMut;

use crate::stamina::stamina::Stamina;
use crate::system::vitals_context::VitalsContext;

/// Creatures' condition beyond health, `CActorCondition` for those with a stamina row: what their bodies did spends
/// stamina, what wears it weighing on walking and jumping, and what hits took from it is lost. The rules keep no
/// state: a step reads the game's settings and writes the world's rows.
#[derive(Clone, Copy, Debug)]
pub struct Vitals;

impl Vitals {
  /// Spends each exertion of the tick, then takes each hit's loss, in order, on the rows of their creatures; a creature
  /// without a stamina row spends nothing.
  pub fn step(context: VitalsContext<'_>) {
    let VitalsContext {
      config,
      stamina,
      exertions,
      losses,
      tick,
    } = context;

    for exertion in exertions {
      let Some(mut row): Option<RowMut<'_, Stamina>> = stamina.get_mut(exertion.creature, tick) else {
        continue;
      };

      if exertion.jumped {
        row.jump(config);
      }

      row.spend(config, (exertion.activity, exertion.game_seconds));
    }

    for loss in losses {
      if let Some(mut row) = stamina.get_mut(loss.creature, tick) {
        row.lose(config, loss.amount);
      }
    }
  }
}
