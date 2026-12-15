use xrf_game_attributes::{AttributeId, AttributeRegistry, AttributeValues, CreatureAttributes};
use xrf_game_objects::ObjectId;
use xrf_game_world::{Online, Store};

use crate::metabolism::metabolism_config::MetabolismConfig;
use crate::stamina::stamina::Stamina;
use crate::stamina::stamina_config::StaminaConfig;
use crate::system::vitals_context::VitalsContext;

/// Creatures' condition beyond health, `CActorCondition` for those with a stamina row: hunger and sobering over game
/// time, what their bodies did spends stamina and satiety restores it, what wears it weighing on walking and jumping,
/// what hits took from it is lost and what items gave it is taken. The rules keep no state: a step reads the game's settings and writes the world's
/// rows.
#[derive(Clone, Copy, Debug)]
pub struct Vitals;

impl Vitals {
  /// Changes each stamina-row creature's satiety and alcohol over the tick's game time, then spends each exertion of
  /// the tick, satiety restoring by its rate as modifiers change it, then takes each hit's loss and each instant change
  /// to stamina, the attribute vitals keeps, in order, on the rows of their creatures; a creature without a stamina row
  /// spends nothing.
  pub fn step(context: VitalsContext<'_>) {
    let VitalsContext {
      config,
      metabolism,
      registry,
      attributes,
      stamina,
      exertions,
      losses,
      changes,
      game_step,
      tick,
    } = context;
    let ids: Vec<ObjectId> = stamina.iter().map(|(id, _)| id).collect();

    for id in ids {
      Self::metabolize((metabolism, registry), attributes, (id, game_step.as_secs_f32(), tick));
    }

    // Every mover exerts itself each tick, standing too, and a creature standing at full stamina spends none of it.
    for exertion in exertions {
      let restore: f32 = Self::get_restore(
        config,
        AttributeValues::new(registry, attributes.get(exertion.creature)),
      );

      stamina.update_if_changed(exertion.creature, tick, |row: &mut Stamina| {
        if exertion.jumped {
          row.jump(config);
        }

        row.spend(config, (exertion.activity, exertion.game_seconds), restore);
      });
    }

    for loss in losses {
      if let Some(mut row) = stamina.get_mut(loss.creature, tick) {
        row.lose(config, loss.amount);
      }
    }

    for change in changes.iter().filter(|change| change.attribute == AttributeId::POWER) {
      if let Some(mut row) = stamina.get_mut(change.creature, tick) {
        row.change(config, change.amount);
      }
    }
  }

  /// Returns the stamina satiety restores a game second (`m_fV_SatietyPower * m_fSatiety`), its rate as modifiers
  /// change it.
  fn get_restore(config: &StaminaConfig, values: AttributeValues<'_>) -> f32 {
    values.get_current(AttributeId::POWER_RESTORE, config.satiety_restore) * values.get_value(AttributeId::SATIETY)
  }

  /// Changes creature `id`'s satiety and alcohol over `seconds` of game time at `tick` as `CActorCondition` does: a
  /// fed creature hungers by the satiety rate (`UpdateSatiety`) and alcohol changes by its rate (`m_fV_Alcohol`), each
  /// held within its range. Nothing is written where nothing changes.
  fn metabolize(
    (metabolism, registry): (&MetabolismConfig, &AttributeRegistry),
    attributes: &mut Store<CreatureAttributes, Online>,
    (id, seconds, tick): (ObjectId, f32, u64),
  ) {
    let values: AttributeValues<'_> = AttributeValues::new(registry, attributes.get(id));
    let satiety: f32 = values.get_value(AttributeId::SATIETY);
    let alcohol: f32 = values.get_value(AttributeId::ALCOHOL);
    let hunger: f32 = if satiety > 0.0 {
      metabolism.satiety_rate * seconds
    } else {
      0.0
    };
    let drink: f32 = metabolism.alcohol_rate * seconds;
    // A sober creature sobers no further.
    let is_drinking: bool = drink != 0.0 && (alcohol > 0.0 || drink > 0.0);

    if hunger == 0.0 && !is_drinking {
      return;
    }

    if !attributes.contains(id) {
      attributes.insert(id, CreatureAttributes::default(), tick);
    }

    if let Some(mut row) = attributes.get_mut(id, tick) {
      if hunger != 0.0 {
        row.change_base(AttributeId::SATIETY, -hunger, registry);
      }

      if is_drinking {
        row.change_base(AttributeId::ALCOHOL, drink, registry);
      }
    }
  }
}
