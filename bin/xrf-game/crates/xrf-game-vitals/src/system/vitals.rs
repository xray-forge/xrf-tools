use xrf_game_attributes::{AttributeId, AttributeSources, AttributeValues, CreatureAttributes};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Online, Store};

use crate::metabolism::metabolism_config::MetabolismConfig;
use crate::stamina::stamina::Stamina;
use crate::stamina::stamina_config::StaminaConfig;
use crate::system::vitals_context::VitalsContext;

/// Rules for the condition of creatures beyond health, as X-Ray's `CActorCondition`: hunger, sobering and stamina. They
/// apply to creatures with a stamina row.
#[derive(Clone, Copy, Debug)]
pub struct Vitals;

impl Vitals {
  /// Changes the satiety, alcohol and stamina of each creature with a stamina row.
  ///
  /// Satiety and alcohol change by the tick's game time. Each exertion then spends stamina, while satiety restores it.
  /// The losses from hits and the instant changes to stamina come last, in order.
  pub fn step(context: VitalsContext<'_>) {
    let VitalsContext {
      config,
      metabolism,
      sources,
      objects,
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
      Self::metabolize(
        metabolism,
        sources,
        objects,
        attributes,
        id,
        game_step.as_secs_f32(),
        tick,
      );
    }

    // Every mover exerts itself in each tick, even standing. A creature that stands at full stamina spends nothing.
    for exertion in exertions {
      let restore: f32 = Self::get_restore(
        config,
        &sources.read(objects, exertion.creature, attributes.get(exertion.creature)),
      );

      stamina.update_if_changed(exertion.creature, tick, |row: &mut Stamina| {
        if exertion.jumped {
          row.jump(config);
        }

        row.spend(config, exertion.activity, exertion.game_seconds, restore);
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

  /// Returns the stamina that satiety restores in a game second, with the modifiers of the rate
  /// (`m_fV_SatietyPower * m_fSatiety`).
  fn get_restore(config: &StaminaConfig, values: &AttributeValues<'_>) -> f32 {
    values.get_current(AttributeId::POWER_RESTORE, config.satiety_restore) * values.get_value(AttributeId::SATIETY)
  }

  /// Changes the satiety (`UpdateSatiety`) and alcohol (`m_fV_Alcohol`) of creature `id` over `seconds` of game time,
  /// within their ranges. Hunger takes satiety, and modifiers may restore it. It writes nothing if nothing changes.
  fn metabolize(
    metabolism: &MetabolismConfig,
    sources: AttributeSources<'_>,
    objects: &ObjectRegistry,
    attributes: &mut Store<CreatureAttributes, Online>,
    id: ObjectId,
    seconds: f32,
    tick: u64,
  ) {
    let values: AttributeValues<'_> = sources.read(objects, id, attributes.get(id));
    let restored: f32 = values.get_current(AttributeId::SATIETY_RESTORE, 0.0);
    let changes: [(AttributeId, f32); 2] = [
      (AttributeId::SATIETY, (restored - metabolism.satiety_rate) * seconds),
      (AttributeId::ALCOHOL, metabolism.alcohol_rate * seconds),
    ]
    .map(|(attribute, change)| {
      let is_changed: bool = values.is_base_changed_by(attribute, change);

      (attribute, if is_changed { change } else { 0.0 })
    });

    if changes.iter().all(|(_, change)| *change == 0.0) {
      return;
    }

    if !attributes.contains(id) {
      attributes.insert(id, CreatureAttributes::default(), tick);
    }

    if let Some(mut row) = attributes.get_mut(id, tick) {
      for (attribute, change) in changes {
        if change != 0.0 {
          row.change_base(attribute, change, sources.get_registry());
        }
      }
    }
  }
}
