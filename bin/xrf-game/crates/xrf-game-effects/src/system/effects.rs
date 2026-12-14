use std::time::Duration;

use xrf_collections::HashMap;
use xrf_game_attributes::{
  AttributeAggregate, AttributeBase, AttributeId, CreatureAttributeChange, CreatureAttributes,
};
use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectId;
use xrf_game_world::{Online, Store};

use crate::active::active_effect::ActiveEffect;
use crate::active::active_effects::ActiveEffects;
use crate::definition::effect_definition::EffectDefinition;
use crate::definition::effect_definitions::EffectDefinitions;
use crate::definition::effect_duration::EffectDuration;
use crate::definition::stack_policy::StackPolicy;
use crate::system::effect_application::EffectApplication;
use crate::system::effect_event::EffectEvent;
use crate::system::effects_context::EffectsContext;

/// The effects on creatures, Unreal's `UAbilitySystemComponent` reduced to its effect container: putting effects on by
/// their stacking, counting lasting ones down and taking them off, and keeping each creature's attribute modifiers the
/// sum of what is on it. The rules keep no state: a step reads the game's definitions and writes the world's rows.
#[derive(Clone, Copy, Debug)]
pub struct Effects;

impl Effects {
  /// Puts `application`'s effects on its target in order: instant changes to stored attributes are made in the target's
  /// row and those to attributes other systems keep (health, stamina, wounds) go to the context's changes, for those
  /// systems to take; none goes to a configured attribute, as `EffectDefinitions::add` refuses one. Lasting effects
  /// stack by their group's policy; the target's modifiers are summed again once.
  pub fn apply(application: EffectApplication<'_>, context: EffectsContext<'_>) {
    let EffectsContext {
      definitions,
      registry,
      active,
      attributes,
      events,
      changes,
      tick,
    } = context;
    let EffectApplication {
      target,
      effects,
      source,
    } = application;
    for &effect in effects {
      let Some(definition) = definitions.get(effect) else {
        continue;
      };

      for change in &definition.changes {
        match registry.get(change.attribute).map(|attribute| attribute.base) {
          Some(AttributeBase::Stored { .. }) => Self::change_row(attributes, target, tick, |row| {
            row.change_base(change.attribute, change.amount, registry);
          }),
          Some(AttributeBase::Owned) => changes.push(CreatureAttributeChange {
            creature: target,
            attribute: change.attribute,
            amount: change.amount,
          }),
          // `EffectDefinitions::add` refused these: a rate has no value to change.
          Some(AttributeBase::Configured) | None => {}
        }
      }

      let remaining: Option<Duration> = match definition.duration {
        EffectDuration::Instant => {
          events.push(EffectEvent::Applied { target, effect });

          continue;
        }
        EffectDuration::HasDuration(duration) => Some(duration),
        EffectDuration::Infinite => None,
      };

      if !active.contains(target) {
        active.insert(target, ActiveEffects::default(), tick);
      }

      let Some(mut row) = active.get_mut(target, tick) else {
        continue;
      };
      let held: Option<usize> = row.effects.iter().position(|held| {
        definitions
          .get(held.effect)
          .is_some_and(|held| held.stacking.group == definition.stacking.group)
      });
      let put: ActiveEffect = ActiveEffect {
        effect,
        source: String::from(source),
        remaining,
        stacks: 1,
      };

      match held {
        None => row.effects.push(put),
        Some(index) if row.effects[index].effect != effect => {
          events.push(EffectEvent::Replaced {
            target,
            effect: row.effects[index].effect,
          });
          row.effects[index] = put;
        }
        Some(index) => Self::stack(&mut row.effects[index], put, definition),
      }

      events.push(EffectEvent::Applied { target, effect });
    }

    let sums: Vec<AttributeAggregate> = Self::sum_modifiers(definitions, active.get(target));

    Self::set_modifiers(attributes, target, sums, tick);
  }

  /// Counts every lasting effect down by the tick's step and takes off those whose time ran out, summing their
  /// creatures' modifiers again.
  pub fn step(time: &LoopTime, context: EffectsContext<'_>) {
    let EffectsContext {
      definitions,
      active,
      attributes,
      events,
      tick,
      ..
    } = context;
    let mut changed: Vec<ObjectId> = Vec::new();

    for (target, mut row) in active.iter_mut(tick) {
      // A row of effects lasting until taken off is read alone, so it keeps its changed tick.
      if row.effects.iter().all(|held| held.remaining.is_none()) {
        continue;
      }

      let before: usize = row.effects.len();

      for held in &mut row.effects {
        // X-Ray counts a booster down in real seconds (`CActorCondition::UpdateBoosters` takes the frame's game time
        // over the time factor), while the rates it raises run in game time; the loop's step is real time, so a
        // booster lasts as long as in X-Ray whatever the clock's factor. One clock would be the obvious fix, and the
        // wrong one here: it would change every item's total effect.
        held.remaining = held.remaining.map(|remaining| remaining.saturating_sub(time.step));
      }

      row.effects.retain(|held| {
        let is_over: bool = held.remaining == Some(Duration::ZERO);

        if is_over {
          events.push(EffectEvent::Expired {
            target,
            effect: held.effect,
          });
        }

        !is_over
      });

      if row.effects.len() != before {
        changed.push(target);
      }
    }

    for target in changed {
      let sums: Vec<AttributeAggregate> = Self::sum_modifiers(definitions, active.get(target));

      Self::set_modifiers(attributes, target, sums, tick);

      if active.get(target).is_some_and(|row| row.effects.is_empty()) {
        active.remove(target);
      }
    }
  }

  /// Applies `put` to `held`, an effect of the same definition, by its definition's policy.
  fn stack(held: &mut ActiveEffect, put: ActiveEffect, definition: &EffectDefinition) {
    match definition.stacking.policy {
      StackPolicy::Replace => *held = put,
      StackPolicy::RefreshDuration => held.remaining = put.remaining,
      StackPolicy::ExtendDuration => {
        held.remaining = held
          .remaining
          .zip(put.remaining)
          .map(|(held, put)| held.saturating_add(put));
      }
      StackPolicy::Stack { limit } => {
        held.stacks = held.stacks.saturating_add(1).min(limit.max(1));
        held.remaining = put.remaining;
      }
    }
  }

  /// Returns the modifiers of the effects in `row` summed per attribute.
  fn sum_modifiers(definitions: &EffectDefinitions, row: Option<&ActiveEffects>) -> Vec<AttributeAggregate> {
    let mut sums: HashMap<AttributeId, AttributeAggregate> = HashMap::new();

    for held in row.map_or(&[][..], |row| row.effects.as_slice()) {
      let Some(definition) = definitions.get(held.effect) else {
        continue;
      };

      for modifier in &definition.modifiers {
        sums
          .entry(modifier.attribute)
          .or_insert_with(|| AttributeAggregate::new(modifier.attribute))
          .add_modifier(modifier, held.stacks);
      }
    }

    sums.into_values().collect()
  }

  /// Writes `aggregates` into `target`'s attribute row, putting one in only where they change something.
  fn set_modifiers(
    attributes: &mut Store<CreatureAttributes, Online>,
    target: ObjectId,
    aggregates: Vec<AttributeAggregate>,
    tick: u64,
  ) {
    if aggregates.is_empty() && !attributes.contains(target) {
      return;
    }

    Self::change_row(attributes, target, tick, |row| row.set_aggregates(aggregates));
  }

  /// Runs `change` on `target`'s attribute row, put in empty where it has none.
  fn change_row(
    attributes: &mut Store<CreatureAttributes, Online>,
    target: ObjectId,
    tick: u64,
    change: impl FnOnce(&mut CreatureAttributes),
  ) {
    if !attributes.contains(target) {
      attributes.insert(target, CreatureAttributes::default(), tick);
    }

    if let Some(mut row) = attributes.get_mut(target, tick) {
      change(&mut row);
    }
  }
}
